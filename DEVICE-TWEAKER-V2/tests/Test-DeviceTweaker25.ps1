# No GUI or system tweaks. Extract actual app functions; mock only registry I/O.
$ErrorActionPreference = 'Stop'
$folder = Split-Path -Parent $PSScriptRoot
. (Join-Path $folder 'Exovance.Core.ps1')
$script:Passed = 0
function Assert-True { param([bool]$Condition, [string]$Message) if (-not $Condition) { throw $Message } }
function Test-Case {
    param([string]$Name, [scriptblock]$Body)
    try { & $Body; $script:Passed++; Write-Host ('PASS: ' + $Name) }
    catch {
        $detail=($_.Exception.Message -replace '[\r\n]+',' ')
        Write-Host ('::error title={0}::{1}' -f $Name,$detail)
        if($env:GITHUB_STEP_SUMMARY){@('### '+$Name,'```text',$_.ToString(),$_.ScriptStackTrace,'```') | Out-File -LiteralPath $env:GITHUB_STEP_SUMMARY -Encoding utf8 -Append}
        throw
    }
}
function Assert-Throws { param([scriptblock]$Body) $caught=$false; try { & $Body } catch {$caught=$true}; Assert-True $caught 'Expected exception.' }
$t=$null; $e=$null
$app = [Management.Automation.Language.Parser]::ParseFile((Join-Path $folder 'Exovance-DeviceTweaker-v2.ps1'),[ref]$t,[ref]$e)
Assert-True ($e.Count -eq 0) ('App syntax: '+($e -join '; '))
$source=$app.Extent.Text
foreach ($name in @('script:Get-AffinityLayoutMetrics','Set-DeviceAffinity','Clear-DeviceAffinity','Set-DeviceMSI','Update-ExovanceLiveIrq','Get-ExovanceDeviceHealthSnapshot','Get-NetworkAdapterMSIRegistryPath','Convert-DeviceTweakerAffinityMaskToUInt64')) {
    $f=@($app.FindAll({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $name},$true))
    Assert-True ($f.Count -eq 1) ('Missing function: '+$name)
    . ([scriptblock]::Create($f[0].Extent.Text))
}

Test-Case 'CPU grid covers every processor with at most four columns and intact SMT pairs' {
    $script:uniformCpuChkWidth=80
    $script:fontCache9=[pscustomobject]@{Height=20}
    $script:htEnabled=$false
    $script:cppcEnabled=$false
    foreach($count in 1..128) {
        $script:cachedLogicalCount=$count
        $m=Get-AffinityLayoutMetrics
        $rows=$m.MaxCoresPerColumn
        Assert-True ($rows -ge 8 -and $rows % 2 -eq 0) "Invalid row count for $count"
        Assert-True ($m.Columns -le 4 -and $m.Columns * $rows -ge $count) "Unreachable CPU for $count"
        Assert-True (($m.Columns-1) * $rows -lt $count) "Unused column for $count"
        Assert-True ($m.RowHeight -ge 36 -and $m.PanelWidth -ge 456) "Insufficient space for $count"
    }
}

function Test-RegistryFixture {
    param([scriptblock]$FixtureBody)
    $script:Values=@{}
    $script:Writes=0
    $script:FailOnWrite=0
    $script:cachedLogicalCount=16
    $script:PhysicalCoreIdByLogicalProcessor=@{4=2;5=2;6=3;7=3}
    Reset-ExovanceWriteFailures
    function Get-ExovanceRegistryState {
        param($RegistryPath,$Name)
        if($script:Values.ContainsKey($Name)){return $script:Values[$Name]}
        return [pscustomobject]@{Name=$Name;Present=$false;Kind=$null;Value=$null}
    }
    function Set-ExovanceRegistryState {
        param($RegistryPath,$State,[switch]$ReturnOriginal)
        if ($ReturnOriginal) { $old=Get-ExovanceRegistryState $RegistryPath $State.Name }
        $script:Writes++
        if($script:Writes -eq $script:FailOnWrite){throw 'Simulated access denied'}
        if($State.Present){$script:Values[$State.Name]=[pscustomobject]@{Name=$State.Name;Present=$true;Kind=$State.Kind;Value=$State.Value}}
        else{$script:Values.Remove($State.Name)}
        if ($ReturnOriginal) { return $old }
    }
    & $FixtureBody
}
if ([Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT) {
    Test-Case 'full embedded WinForms C# compiles on Windows' {
        $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Add-DeviceTweakerMergedTypesFromSource'},$true)
        . ([scriptblock]::Create($fn.Extent.Text))
        function Test-DeviceTweakerMergedTypesAvailable { return $false }
        Add-Type -AssemblyName System.Windows.Forms,System.Drawing,System.Management
        Add-DeviceTweakerMergedTypesFromSource -CacheAssemblyPath $null
        Assert-True ($null -ne ('DeviceTweakerFormFactory' -as [type])) 'Embedded C# types missing.'
    }
}
Test-Case 'NIC MSI uses the specific controller and rejects a partial PCI instance' {
    $dev=[pscustomobject]@{Category='Network';ConfigPath='HKLM:\SYSTEM\CurrentControlSet\Enum\PCI\VEN_10EC&DEV_8168\2';RegistryPath='FAKE-CLASS';DisplayName='Same'}
    Assert-True ((Get-NetworkAdapterMSIRegistryPath $dev) -eq $dev.ConfigPath) 'Wrong PCI instance.'
    $dev.ConfigPath=$dev.ConfigPath.TrimEnd('2').TrimEnd('\')
    Assert-True (-not (Test-ExovanceNetworkWritable $dev)) 'No instance suffix.'
}
Test-Case 'restore distinguishes explicit zero from absent registry values' {
    Test-RegistryFixture {
        $row=[pscustomobject]@{'IRQ affinity mask'='0x0';'IRQ device policy'=$null;'IRQ priority'=0;MSIEnabled=$null;MessageLimit=0}
        Restore-ExovanceInterruptSettings 'HKLM:\FAKE' $row
        Assert-True ($script:Values.Count -eq 3 -and $script:Values.AssignmentSetOverride.Value.Length -eq 8 -and $script:Values.MessageNumberLimit.Value -eq 0) 'Lost zero or added missing flag'
        $script:FailOnWrite=$script:Writes+3
        $row.'IRQ affinity mask'='0x4'; $row.'IRQ device policy'=4
        Assert-Throws {Restore-ExovanceInterruptSettings 'HKLM:\FAKE' $row}
        Assert-True ($script:Values.Count -eq 3 -and [BitConverter]::ToUInt64($script:Values.AssignmentSetOverride.Value,0) -eq 0) 'Partial restore'
    }
}
Test-Case 'APPLY only dispatches the previewed GPU priority, never touches storage or a cancelled edit' {
    foreach ($fnName in @('Get-CurrentMSI','Get-CurrentPriority','Get-CurrentAffinity','Get-CurrentDevicePolicy','Calculate-AffinityHex')) {
        $fn = $app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $fnName},$true)
        . ([scriptblock]::Create($fn.Extent.Text))
    }
    $handler=$app.Find({param($n) $n -is [Management.Automation.Language.InvokeMemberExpressionAst] -and $n.Expression.Extent.Text -eq '$btnApply' -and $n.Member.Value -eq 'Add_Click'},$true)
    $text=$handler.Arguments[0].ScriptBlock.Extent.Text
    $apply=[scriptblock]::Create($text.Substring(1,$text.Length-2))
    $script:cachedLogicalCount=8
    $script:CLIMode=$false
    $script:cachedScriptDir=$PSScriptRoot
    $deviceList=@(
        [pscustomobject]@{DisplayName='GPU';Role='GPU';Category='PCI';RegistryPath='FAKE-GPU'},
        [pscustomobject]@{DisplayName='SSD';Role='Storage';Category='PCI';RegistryPath='FAKE-SSD'})
    $deviceControls=@{}
    foreach($d in $deviceList) {
        $deviceControls[$d]=@{PolicyCombo=@{SelectedIndex=0};CheckBoxes=@();MSICombo=@{SelectedItem='Disabled'};MsgLimitBox=@{Text='Unlimited'};PriorityCombo=@{SelectedItem='Normal'}}
    }
    $calls=[Collections.Generic.List[string]]::new()
    function Get-DeviceTweakerRegistryValueState { @{Present=$false} }
    function Get-ExovanceUsbPortMap { @() }
    function Get-ExovancePlatformSnapshot {}
    function Enter-DeviceTweakerUiAction { Reset-ExovanceWriteFailures; return $true }
    function Exit-DeviceTweakerUiAction {}
    function Refresh-DeviceUI {}
    function Set-ExovanceUiFeedback {}
    function ConvertTo-DeviceTweakerFastSortedUniqueIntArray { @() }
    function Show-DarkMessageBox {param($Title,$Message) if($Title -ne 'Done'){throw $Message}}
    function Show-ExovancePlanPreviewDialog {param($Changes) $calls.Add("preview $($Changes.Count) $($Changes[0].Device)");return $proceedTest}
    function Remove-DeviceTweakerRegistryValue { throw 'Unexpected deletion' }
    function Set-DevicePolicy { throw 'Unexpected policy write' }
    function Set-DeviceAffinity { throw 'Unexpected affinity change' }
    function Set-DevicePriority { $calls.Add("priority $args");return $true }
    function Set-DeviceMSI { throw 'Unexpected MSI change' }
    & $apply
    Assert-True ($calls.Count -eq 0) 'No changes requested.'
    $deviceControls[$deviceList[0]].PriorityCombo.SelectedItem='High'
    $proceedTest=$false
    & $apply
    Assert-True (($calls -join ',') -eq 'preview 1 GPU') 'Cancellation wrote state.'
    $calls.Clear()
    $proceedTest=$true
    & $apply
    Assert-True (($calls -join ',') -eq 'preview 1 GPU,priority FAKE-GPU 3') "Unapproved writes: $calls"
}
Test-Case 'MSI requires a started verified device and valid message count' {
    $cap=[pscustomobject]@{Started=$true;Known=$true;SupportsMsi=$true;SupportsMsiX=$false;MaxMessages=16}
    Assert-ExovanceMsiRequest $cap 8
    Assert-Throws {Assert-ExovanceMsiRequest $cap 3}
    Assert-Throws {Assert-ExovanceMsiRequest $cap 32}
    $cap.SupportsMsiX=$true
    Assert-ExovanceMsiRequest $cap 3
    Assert-Throws {Assert-ExovanceMsiRequest $cap 17}
    $cap.Known=$false
    Assert-Throws {Assert-ExovanceMsiRequest $cap $null}
    $cap.Known=$true; $cap.Started=$false
    Assert-Throws {Assert-ExovanceMsiRequest $cap 1}
}
Test-Case 'validated backups keep history and bind to exact device instance before restore' {
    $script:cachedLogicalCount=16
    function Get-RelativeRegistryPath { param($Path) $Path }
    $dev=[pscustomobject]@{Category='PCI';Role='GPU';RegistryPath='PCI\SAME\2';DisplayName='GPU'}
    $same=[pscustomobject]@{Category='PCI';Role='GPU';RegistryPath='PCI\SAME\1';DisplayName='GPU'}
    $data=[pscustomobject]@{ReservedCpuSets=$null;MouseThrottle=8;Devices=@(
        [pscustomobject]@{RegistryPath=$dev.RegistryPath;Category='PCI';'IRQ device policy'=4;'IRQ priority'=2;'IRQ affinity mask'='0x4';MessageLimit=$null;MSIEnabled=1})}
    $dir=Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
    $null=[IO.Directory]::CreateDirectory($dir)
    try {
        $path=Join-Path $dir 'backup.json'
        Save-ExovanceBackup $path $data
        $data.MouseThrottle=$null
        Save-ExovanceBackup $path $data
        Assert-True (@(Get-ChildItem -LiteralPath $dir -Filter '*.json').Count -eq 2) 'Previous snapshot lost.'
        $loaded=Get-Content -Raw -LiteralPath $path|ConvertFrom-Json
        $matchesFound=@(Get-ExovanceRestoreTargets $loaded @($same,$dev))
        Assert-True ($matchesFound.Count -eq 1 -and $matchesFound[0].RegistryPath -eq $dev.RegistryPath) 'Wrong instance.'
        Assert-Throws {Get-ExovanceRestoreTargets $loaded @($same)}
        Assert-Throws {Assert-ExovanceBackup ([pscustomobject]@{Devices=@()})}
        $loaded.Devices[0].'IRQ affinity mask'='0x10000'
        Assert-Throws {Save-ExovanceBackup $path $loaded}
        $loaded.Devices[0].'IRQ affinity mask'='0x1'
        $loaded.PSObject.Properties.Remove('ReservedCpuSets')
        Assert-Throws {Assert-ExovanceBackup $loaded}
    } finally { Remove-Item -Recurse -Force -LiteralPath $dir }
}
Test-Case 'Auto and Alternate keep both driver families and skip virtual NICs in mixed plans' {
    $cx=[pscustomobject]@{Category='Network';Role='NetAdapterCx';PNPID='PCI\VEN_10EC&DEV_8168\1'}
    $ndis=[pscustomobject]@{Category='Network';Role='NDIS';PNPID='PCI\VEN_1234&DEV_5678\1'}
    $vpn=[pscustomobject]@{Category='Network';Role='NDIS';PNPID='SWD\WINTUN\1'}
    $unknown=[pscustomobject]@{Category='Network';Role='Other';PNPID='PCI\VEN_1234&DEV_5678\2'}
    $gpu=[pscustomobject]@{Category='PCI';Role='GPU'}
    $devices=@($gpu,$cx,$ndis,$vpn,$unknown)
    foreach ($mode in @('KEEP','', 'unknown','RSS','IRQ','BOTH')) {
        $targets=@(Get-ExovanceAutoPlanDevices -Devices $devices -Mode $mode)
        $expected=switch ($mode) { 'RSS' {'GPU,NDIS'} 'IRQ' {'GPU,NetAdapterCx,NDIS'} 'BOTH' {'GPU,NetAdapterCx,NDIS'} default {'GPU'} }
        Assert-True (($targets.Role -join ',') -eq $expected) "Unexpected devices for '$mode'."
    }
    Assert-True ((Get-ExovanceAutoNetworkMode $cx BOTH) -eq 'IRQ') 'NetAdapterCx advertised RSS.'
    Assert-True (@(Get-ExovanceAutoPlanDevices @($cx,$vpn)).Count -eq 0) 'Default plan included a NIC.'
    foreach ($modeName in @('autoNdisAffinityMode','secretNdisAffinityMode')) {
        Assert-True ($source.Contains('Get-ExovanceAutoPlanDevices -Devices $deviceList -Mode $script:'+$modeName)) "Missing plan filter for $modeName."
    }
}
Test-Case 'After snapshot includes read-only adapters even inside a filtered plan' {
    $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Exit-DeviceTweakerUiAction'},$true)
    . ([scriptblock]::Create($fn.Extent.Text))
    function Get-PhysicalCoreCount {8}
    function Update-ExovanceDeviceLogSnapshot {param($Devices,$LogicalCount,$PhysicalCount,$Phase) $script:Captured=$Phase+' '+($Devices.Role -join ',')}
    function Complete-ExovanceLoggedAction {param($State,$Text)}
    $script:ExovanceLogSession=@{ActiveAction=$true}
    $script:deviceList=@([pscustomobject]@{Role='GPU'},[pscustomobject]@{Role='NetAdapterCx'},[pscustomobject]@{Role='VPN'})
    try {
        $script:Captured=''
        & { $deviceList=@($script:deviceList[0]); Exit-DeviceTweakerUiAction }
        Assert-True ($script:Captured -eq 'After GPU,NetAdapterCx,VPN') 'Filtered plan leaked into snapshot.'
    } finally { $script:ExovanceLogSession=$null; $script:deviceList=$null }
}
Test-Case 'MachineDefault removes the old CPU 4 mask without changing MSI or priority' {
    Test-RegistryFixture {
        Set-ExovanceAffinityPolicy 'FAKE' 4 ([BitConverter]::GetBytes([uint64]16))
        Assert-True ($script:Values.ContainsKey('AssignmentSetOverride')) 'Fixture mask missing.'
        Set-ExovanceAffinityPolicy 'FAKE' 0
        Assert-True ($script:Values.Count -eq 1 -and $script:Values.DevicePolicy.Value -eq 0) 'MachineDefault left a mask or wrote another setting.'
    }
}
Test-Case 'RSS keep mode skips writes and RSS failure cannot trigger late IRQ cleanup' {
    Assert-True ((Resolve-ExovanceNdisMode OK KEEP) -eq 'KEEP') 'No driver-default choice.'
    $fn = $app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Invoke-ExovanceSafeMsiAndPriority'},$true)
    . ([scriptblock]::Create($fn.Extent.Text))
    function Get-NetworkAdapterMSIRegistryPath {'FAKE-NIC'}
    function Remove-DeviceTweakerRegistryValue {throw 'Late delete'}
    function Set-DevicePolicy {throw 'Late policy write'}
    function Set-DeviceMSI {throw 'Late MSI write'}
    $nic=[pscustomobject]@{Category='Network';Role='NDIS';PNPID='PCI\VEN_1234&DEV_5678\1';RegistryPath='FAKE-CLASS'}
    Invoke-ExovanceSafeMsiAndPriority -Device $nic -NdisMode RSS -AssignedCores @(2)
    function Test-ExovanceDeviceMsiCapable { return $true }
    function Set-DevicePriority {throw 'Late priority write'}
    Invoke-ExovanceSafeMsiAndPriority -Device $nic -NdisMode KEEP -ApplyNdisMsi $true -AssignedCores @(2)
    $nic.Role='NetAdapterCx'
    foreach ($mode in @('KEEP','RSS')) {
        Invoke-ExovanceSafeMsiAndPriority -Device $nic -NdisMode $mode -ApplyNdisMsi $true -AssignedCores @(4)
    }
}
if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) {
    $native=[regex]::Match($source,'(?s)public sealed class PciMsiCapabilityInfo.*?(?=public sealed class DeviceRow)')
    Add-Type -TypeDefinition ("using System; using System.Text; using System.Runtime.InteropServices; using Microsoft.Win32.SafeHandles;`n"+$native.Value)
}
Test-Case 'IRQ resources distinguish multi-message MSI, multi-descriptor MSI-X and ambiguous single vectors' {
    $buf=[byte[]]::new(40); $buf[0]=1; $buf[16]=1; $buf[20]=2; $buf[22]=3; $buf[26]=8
    $info=[PciMsiCapabilityInfo]::new()
    Assert-True ([DeviceTweakerPciMsiNative]::DescribeResources($buf,$true,$info) -and $info.LiveIrqModeText -eq 'MSI (8)') 'Raw.MessageCount lost.'
    Assert-True ([DeviceTweakerPciMsiNative]::DescribeResources($buf,$false,$info) -and $info.LiveIrqModeText -eq 'MSI/MSI-X (?)') 'Translated level misread as message count.'
    $buf[26]=1
    Assert-True ([DeviceTweakerPciMsiNative]::DescribeResources($buf,$true,$info) -and $info.LiveIrqModeText -eq 'MSI/MSI-X (1)') 'Ambiguous mode claimed as confirmed.'
    $buf=[byte[]]($buf+$buf[20..39]);$buf[16]=2
    Assert-True ([DeviceTweakerPciMsiNative]::DescribeResources($buf,$true,$info) -and $info.LiveIrqModeText -eq 'MSI-X (2)') 'MSI-X allocation misread.'
    $buf[42]=0
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResources($buf,$true,$info)) 'Mixed resources accepted.'
    $buf[16]=3
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResources($buf,$true,$info)) 'Truncated buffer accepted.'
}
Test-Case 'IRQ refresh drops a stale reading while preserving pending edits' {
    Assert-True ($source -notmatch 'cachedIrqAllocations|Get-DeviceIRQCounts|Apply-IRQCountsForUI') 'Legacy IRQ fallback returned.'
    $deviceList=@([pscustomobject]@{RegistryPath='ROOT\FAKE';Category='PCI'})
    $deviceControls=@{}
    $ui=@{MsiCapSummary='MSI-X (9)';MSICombo=@{SelectedItem='Enabled'}}
    $deviceControls[$deviceList[0]]=$ui
    Update-ExovanceLiveIrq
    $first=$ui.LiveIrq
    Update-ExovanceLiveIrq
    Assert-True ($ui.MsiCapSummary -eq 'IRQ ?' -and $ui.MSICombo.SelectedItem -eq 'Enabled') 'Stale label or lost edit.'
    Assert-True ($null -ne $first -and -not [object]::ReferenceEquals($ui.LiveIrq,$first)) 'Negative IRQ probe was cached.'
}
Test-Case 'health separates unknown data from verified line allocations' {
    $dev=[pscustomobject]@{DisplayName='GPU';Category='PCI'}
    $script:deviceList=@($dev)
    $deviceControls=@{}
    $deviceControls[$dev]=@{MsiCapKnown=$true;MsiCapSupported=$true;LiveIrq=@{LiveIrqKnown=$false;LiveIrqIsMessage=$false}}
    try {
        $health=Get-ExovanceDeviceHealthSnapshot
        Assert-True ($health.UnknownIrq -eq 1 -and $health.MsiOffCapable.Count -eq 0) 'Unknown became INTx.'
        $deviceControls[$dev].LiveIrq.LiveIrqKnown=$true
        $health=Get-ExovanceDeviceHealthSnapshot
        Assert-True ($health.UnknownIrq -eq 0 -and $health.MsiOffCapable.Count -eq 1) 'INTx missing.'
    } finally { $script:deviceList=$null }
}
Test-Case 'limit-only MSI changes preserve absence and paired writes recover after failure' {
    Test-RegistryFixture {
        Assert-True (Set-DeviceMSI 'HKLM:\FAKE' 0 4 -PreserveMode) 'Limit write failed'
        Assert-True ($script:Values.Count -eq 1 -and $script:Values.MessageNumberLimit.Value -eq 4) 'Created an implicit MSI override'
        $script:FailOnWrite=$script:Writes+2
        Assert-True (-not (Set-DeviceMSI 'HKLM:\FAKE' 1 8)) 'False MSI success'
        Assert-True ($script:Values.Count -eq 1 -and $script:Values.MessageNumberLimit.Value -eq 4) 'Partial MSI settings'
        $script:FailOnWrite=$script:Writes+2
        Assert-True (-not (Set-DeviceAffinity 'HKLM:\FAKE' '4')) 'False affinity success'
        Assert-True ($script:Values.Count -eq 1) 'Partial CPU settings'
    }
}
if ('ExovanceRawInputPollingForm' -as [type]) {
    Test-Case 'Polling Test counts batched motion but excludes batched intervals and second mouse' {
        $form=[ExovanceRawInputPollingForm]::new(0,'',0,'')
        $flags=[Reflection.BindingFlags]'Instance,NonPublic'
        $ptr=[Runtime.InteropServices.Marshal]::AllocHGlobal(48)
        try {
            [Runtime.InteropServices.Marshal]::Copy([byte[]]::new(48),0,$ptr,48)
            [Runtime.InteropServices.Marshal]::WriteInt32($ptr,36,1)
            $record=$form.GetType().GetMethod('RecordInput',$flags)
            $tick=[long][Diagnostics.Stopwatch]::Frequency
            foreach($n in 1..5) {
                [Runtime.InteropServices.Marshal]::WriteIntPtr($ptr,8,[IntPtr]([int]($n -eq 5)+1))
                $ts=[long]($tick + $tick * $n / 1000)
                $null=$record.Invoke($form,[object[]]@($ptr,48,$ts,($n -eq 3)))
            }
            foreach($pair in @(@('_totalSamples',4),@('batchedSamples',1),@('_intervalCount',1))) {
                Assert-True ($form.GetType().GetField($pair[0],$flags).GetValue($form) -eq $pair[1]) "Bad count for $($pair[0])"
            }
        } finally { [Runtime.InteropServices.Marshal]::FreeHGlobal($ptr); $form.Dispose() }
    }
    Test-Case 'Polling Test reader exits on fast close and normal disposal' {
        foreach ($delay in @(0,150)) {
            $form=[ExovanceRawInputPollingForm]::new(1000,'Test',1000,'Test')
            try {
                $null=$form.Handle
                $thread=$form.GetType().GetField('reader','Instance,NonPublic').GetValue($form)
                Start-Sleep -Milliseconds $delay
            } finally { $form.Dispose() }
            Assert-True ($null -ne $thread -and $thread.Join(2000)) 'Raw Input thread still alive.'
        }
    }
}
Write-Host ('Exovance checks: {0} passed. No hardware settings were applied.' -f $script:Passed)
exit 0
