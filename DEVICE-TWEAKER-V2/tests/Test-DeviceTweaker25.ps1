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
        $row.'IRQ affinity mask'='0x4'; $row.'IRQ device policy'=4; $row.'IRQ priority'=3
        Assert-Throws {Restore-ExovanceInterruptSettings 'HKLM:\FAKE' $row}
        Assert-True ($script:Values.Count -eq 3 -and [BitConverter]::ToUInt64($script:Values.AssignmentSetOverride.Value,0) -eq 0) 'Partial restore'
    }
}
Test-Case 'Restore rejects invalid CPU topology, duplicate RSS names and absent DWORD payloads' {
    Test-RegistryFixture {
        $row=[pscustomobject]@{Category='PCI';RegistryPath='GPU';'IRQ device policy'=$null;'IRQ priority'=0;'IRQ affinity mask'=$null;MessageLimit=$null;MSIEnabled=$null}
        $data=[pscustomobject]@{Devices=@($row);ReservedCpuSets=[Convert]::ToBase64String([BitConverter]::GetBytes(([uint64]1 -shl 63)))}
        Assert-Throws { Assert-ExovanceBackup $data }
        $data.ReservedCpuSets=$null
        Assert-ExovanceBackup $data
        $rss=@(Get-ExovanceRssSnapshot 'NIC')
        $rss[1].Name=$rss[0].Name.ToUpperInvariant()
        Assert-Throws { Restore-ExovanceRssSnapshot 'NIC' $rss }
        $rss=@(Get-ExovanceRssSnapshot 'NIC')
        $rss[0].Present=$true
        $rss[0].Kind='DWord'
        $rss[0].PSObject.Properties.Remove('Value')
        Assert-Throws { Restore-ExovanceRssSnapshot 'NIC' $rss }
        Assert-True ($script:Writes -eq 0) 'Invalid payload caused a write.'
    }
}
Test-Case 'A dialog result cannot turn failed restore into success' {
    $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Restore-DeviceSettings'},$true)
    . ([scriptblock]::Create($fn.Extent.Text))
    function Get-DeviceTweakerBackupSearchReport { 'Missing' }
    function Show-DarkMessageBox { return 1 }
    function Test-DeviceTweakerBackupJson { return $false }
    foreach($path in @((Join-Path $PSScriptRoot 'Missing.backup.json'),(Join-Path $folder 'README.md'))) {
        $result=Restore-DeviceSettings $path
        Assert-True ($result -is [bool] -and -not $result) 'Error dialog leaked into output.'
    }
}
Test-Case 'Multi-device restore rolls back even a silently ignored write, and reports rollback failures' {
    $sim=@{Values=@{}; Writes=0; FailAt=0; IgnoreAt=0; BlockRevert=$false; ReadDenied=$false}
    function Get-ExovanceRegistryState {
        param($RegistryPath,$Name)
        if ($sim.ReadDenied -and $RegistryPath -like 'B*') { throw 'Read denied' }
        $key="$RegistryPath|$Name"
        if ($sim.Values.ContainsKey($key)) { return $sim.Values[$key] }
        return [pscustomobject]@{Name=$Name;Present=$false;Kind=$null;Value=$null}
    }
    function Set-ExovanceRegistryState {
        param($RegistryPath,$State)
        $sim.Writes++
        if ($sim.Writes -eq $sim.IgnoreAt) { return }
        if ($sim.BlockRevert -and $sim.Writes -gt $sim.FailAt -and $RegistryPath -like 'A*') { throw 'Denied rollback' }
        $key="$RegistryPath|$($State.Name)"
        if ($State.Present) { $sim.Values[$key]=$State } else { $sim.Values.Remove($key) }
        if ($sim.Writes -eq $sim.FailAt) { throw 'Failed after write' }
    }
    $plan=[Collections.Generic.List[object]]::new()
    $row=[pscustomobject]@{'IRQ device policy'=4;'IRQ priority'=3;'IRQ affinity mask'='0x4';MessageLimit=1;MSIEnabled=1}
    Restore-ExovanceInterruptSettings 'A' $row -Plan $plan
    Restore-ExovanceInterruptSettings 'B' $row -Plan $plan
    $sim.ReadDenied=$true
    Assert-Throws { Invoke-ExovanceRestorePlan $plan.ToArray() }
    Assert-True ($sim.Writes -eq 0) 'Write on failed preflight.'
    $sim.ReadDenied=$false
    foreach($index in 1..10) {
        $sim.Writes=0
        $sim.FailAt=$index
        Assert-Throws { Invoke-ExovanceRestorePlan $plan.ToArray() }
        Assert-True ($sim.Values.Count -eq 0 -and $sim.Writes -eq 2*$index) "Incorrect rollback after write $index"
    }
    $sim.Writes=0
    $sim.FailAt=0
    $sim.IgnoreAt=9
    Assert-Throws { Invoke-ExovanceRestorePlan $plan.ToArray() }
    Assert-True ($sim.Values.Count -eq 0 -and $sim.Writes -eq 18) 'Silent failure was missed'
    $sim.Writes=0
    $sim.IgnoreAt=0
    Invoke-ExovanceRestorePlan $plan.ToArray()
    Invoke-ExovanceRestorePlan $plan.ToArray()
    Assert-True ($sim.Writes -eq 10 -and $sim.Values.Count -eq 10) 'Unchanged settings were rewritten'
    $sim.Values.Clear()
    $sim.Writes=0
    $sim.FailAt=8
    $sim.BlockRevert=$true
    $reason=''
    try { Invoke-ExovanceRestorePlan $plan.ToArray() } catch { $reason=$_.Exception.Message }
    Assert-True ($reason -match 'Rollback incomplete' -and $reason -match 'Denied rollback') 'Rollback failure was hidden.'
}
Test-Case 'Reset refuses a stale confirmation and invalidates the saved kernel snapshot' {
    Test-RegistryFixture {
        $previous=$script:StartupModel
        $script:StartupModel=[pscustomobject]@{ReservedCpuSetsSnapshotLoaded=$true}
        try {
            $script:Values['ReservedCpuSets']=[pscustomobject]@{Name='ReservedCpuSets';Kind='Binary';Value=[byte[]]@(1,0,0,0,0,0,0,0);Present=$true}
            $entry=[pscustomobject]@{Path='Kernel';State=@{Name='ReservedCpuSets';Present=$false};Original=@{Present=$true;Kind='Binary';Value=[byte[]]::new(8)}}
            Assert-Throws { Invoke-ExovanceRestorePlan @($entry) }
            Assert-True ($script:Writes -eq 0) 'Stale kernel mask was deleted.'
            $entry.Original.Value[0]=1
            Invoke-ExovanceRestorePlan @($entry)
            Assert-True ($script:Writes -eq 1 -and -not $script:StartupModel.ReservedCpuSetsSnapshotLoaded) 'Kernel cache remained stale.'
        } finally { $script:StartupModel=$previous }
    }
}
Test-Case 'After Apply, NDIS synchronizes both IRQ and RSS including hidden controls' {
    $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Sync-ExovanceNdisViews'},$true)
    . ([scriptblock]::Create($fn.Extent.Text))
    function Get-CurrentAffinity { param($Path,$Rss,[switch]$PreserveAbsence) if($Rss -and $Path -eq 'CLASS'){return '0x6'}; if(!$Rss -and $Path -eq 'PCI'){return '0x10'}; throw 'Wrong path' }
    function Get-CurrentDevicePolicy { param($Path) if ($Path -ne 'PCI') { throw 'Wrong policy path' }; 4 }
    function Get-CurrentNumRssQueues { param($Path) if ($Path -ne 'CLASS') { throw 'Wrong queues path' }; 2 }
    $dev=@{RegistryPath='CLASS';ConfigPath='PCI'}
    $ui=@{NativeState=@{NdisIrqAffinity='0x4';InitialValue='0x0';InitialNumQueues=1};PolicyCombo=@{Items=@(0..5);SelectedIndex=0}}
    $snapshot=Sync-ExovanceNdisViews $dev $ui
    Assert-True ($snapshot.Affinity -eq '0x10' -and $ui.NativeState.NdisIrqAffinity -eq '0x10' -and $ui.PolicyCombo.SelectedIndex -eq 4) 'Old IRQ view retained.'
    Assert-True ($ui.NativeState.InitialNumQueues -eq 2 -and $ui.NativeState.InitialValue -eq '0x6') 'Old RSS view retained.'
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
Test-Case 'Paired PnP lists must agree and a rejected read clears previous evidence' {
    $raw=[byte[]]::new(40); $raw[0]=1; $raw[16]=1; $raw[20]=2; $raw[22]=2; $raw[26]=8
    $translated=$raw.Clone(); $translated[26]=0
    $info=[PciMsiCapabilityInfo]::new()
    Assert-True ([DeviceTweakerPciMsiNative]::DescribeResourcePair($raw,$translated,$info)) 'Valid pair rejected.'
    Assert-True ($info.LiveIrqCount -eq 8 -and $info.ResourceSource -eq 'PnP Raw + Translated') 'Lost Raw message count or source.'
    $translated[22]=0
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResourcePair($raw,$translated,$info)) 'Contradictory types accepted.'
    Assert-True (-not $info.LiveIrqKnown -and $info.LiveIrqCount -eq 0 -and $info.DescriptorCount -eq 0 -and $info.LiveIrqModeText -eq 'Unknown') 'Old valid reading survived failure.'
    $translated[22]=2
    $two=[byte[]]($translated+$translated[20..39]); $two[16]=2
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResourcePair($raw,$two,$info)) 'Descriptor count mismatch accepted.'
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResourcePair([byte[]]::new(0),$translated,$info)) 'Invalid Raw ignored.'
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResourcePair($raw,[byte[]]::new(0),$info)) 'Invalid Translated ignored.'
    Assert-True ([DeviceTweakerPciMsiNative]::DescribeResourcePair($null,$translated,$info) -and $info.LiveIrqCount -eq 0) 'Translated fallback inferred a message count.'
    Assert-True ([DeviceTweakerPciMsiNative]::DescribeResourcePair($raw,$null,$info) -and $info.LiveIrqCount -eq 8) 'Raw-only fallback failed.'
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResourcePair($null,$null,$info)) 'Missing resources accepted.'
}
Test-Case 'PCI capability contradictions never produce a positive IRQ reading' {
    $raw=[byte[]]::new(40); $raw[0]=1; $raw[16]=1; $raw[20]=2; $raw[22]=2; $raw[26]=1
    $info=[PciMsiCapabilityInfo]::new(); $info.Known=$true; $info.SupportMask=2; $info.SupportsMsi=$true
    $two=[byte[]]($raw+$raw[20..39]); $two[16]=2
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResourcePair($two,$null,$info)) 'Reported MSI-X on MSI-only hardware.'
    $raw[26]=32
    Assert-True ([DeviceTweakerPciMsiNative]::DescribeResourcePair($raw,$null,$info) -and $info.LiveIrqCount -eq 32) 'MSI allocation was incorrectly limited to 16.'
    $info.SupportMask=4; $info.SupportsMsi=$false; $info.SupportsMsiX=$true
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResourcePair($raw,$null,$info)) 'Reported MSI on MSI-X-only hardware.'
    Assert-True ([DeviceTweakerPciMsiNative]::DescribeResourcePair($two,$null,$info)) 'Valid MSI-X allocation rejected.'
    $info.SupportMask=12
    Assert-True (-not [DeviceTweakerPciMsiNative]::DescribeResourcePair($two,$null,$info)) 'Unrecognized PCI flags accepted.'
}
Test-Case 'Read-only tunnel does not create CPU zero, RSS or missing IRQ warnings' {
    $vpn=[pscustomobject]@{DisplayName='WireGuard';Category='Network';Role='NDIS';PNPID='SWD\WINTUN\1'}
    $nic=[pscustomobject]@{DisplayName='Realtek';Category='Network';Role='NetAdapterCx';PNPID='PCI\VEN_10EC&DEV_8168\1'}
    $script:deviceList=@($vpn,$nic)
    $deviceControls=@{}
    $deviceControls[$vpn]=@{NdisIrqToggle=@{Checked=$false};CheckBoxes=@(@{Tag=0;Checked=$true});NumQueues=@{Value=1}}
    $deviceControls[$nic]=@{MsiCapKnown=$true;MsiCapSupported=$false;LiveIrq=@{LiveIrqKnown=$true;LiveIrqIsMessage=$false}}
    try {
        $health=Get-ExovanceDeviceHealthSnapshot
        Assert-True ($health.TotalDevices -eq 2 -and $health.ExcludedNetwork -eq 1) 'Lost device or included read-only NIC.'
        Assert-True ($health.Core0Devices.Count -eq 0 -and $health.UnknownIrq -eq 0 -and $health.PinnedDevices -eq 0) 'Tunnel created false IRQ or CPU warning.'
        Assert-True ($health.LineIrq -eq 1 -and $health.MsiOffCapable.Count -eq 0) 'Line count conflated with MSI-capable warnings.'
    } finally { $script:deviceList=$null }
}
Test-Case 'Automatic plans preserve MSI and priority on skipped devices and secondary iGPU resets' {
    foreach ($name in @('Invoke-ExovanceSafeMsiAndPriority','New-ExovanceGpuActions','Invoke-ExovanceGpuAction','Test-ExovanceIntegratedGpu','Test-ExovanceSecondaryIntegratedGpu','Get-ExovanceRecommendedPriority')) {
        $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $name},$true)
        . ([scriptblock]::Create($fn.Extent.Text))
    }
    $writes = [System.Collections.Generic.List[string]]::new()
    function Clear-DeviceAffinity { param($Path) $writes.Add("clear $Path"); return $true }
    function Set-DeviceAffinity { param($Path,$Mask) $writes.Add("assign $Path $Mask"); return $true }
    function Test-DeviceTweakerStorageDevice { return $false }
    function Test-ExovanceProtectedPciAudio { return $false }
    function Test-ExovanceDeviceMsiCapable { return $true }
    function Set-DeviceMSI { param($Path,$Value,$Limit,[switch]$PreserveMessageLimit) $writes.Add("MSI $Path $Value $PreserveMessageLimit"); return $true }
    function Set-DevicePriority { param($Path,$Priority) $writes.Add("priority $Path $Priority"); return $true }
    $gpu=[pscustomobject]@{Category='PCI';Role='GPU';DisplayName='NVIDIA GeForce RTX 4060';RegistryPath='discrete'}
    $igpu=[pscustomobject]@{Category='PCI';Role='GPU';DisplayName='Intel(R) UHD Graphics';RegistryPath='integrated'}
    $usb=[pscustomobject]@{Category='USB';RegistryPath='usb'}
    $deviceList=@($igpu,$gpu)
    $map=@{}
    foreach ($cores in @($null, @())) {
        Invoke-ExovanceSafeMsiAndPriority -Device $usb -AssignedCores $cores
        Invoke-ExovanceSafeMsiAndPriority -Device $gpu -AssignedCores $cores
    }
    foreach ($pair in @(@(),@(0,2),@(4),@(6,6))) {
        $actions=New-ExovanceGpuActions -Gpus @($gpu) -CommonPair $pair
        Assert-True ($actions[$gpu].Mode -eq 'Keep' -and $actions[$gpu].After -like '*Keep affinity*') 'Missing or invalid pair was not preserved.'
        Invoke-ExovanceGpuAction $gpu $actions[$gpu] $map
    }
    Assert-True ($writes.Count -eq 0) 'Skipped devices received writes.'
    $reserved=@{}; $reserved[$gpu]=@{Cores=@(12,14)}
    foreach ($dual in @($false,$true)) {
        $writes.Clear()
        $actions=if ($dual) { New-ExovanceGpuActions $deviceList -ReservedPairs $reserved } else { New-ExovanceGpuActions $deviceList -CommonPair @(12,14) }
        Assert-True ($actions[$igpu].After -like '*MachineDefault*keep MSI and priority*') 'Preview must describe an affinity-only reset.'
        Assert-True ($actions[$gpu].After -like '*12,14*Pri=High*') 'Preview omitted the discrete GPU assignment.'
        foreach ($d in $deviceList) {
            Invoke-ExovanceGpuAction $d $actions[$d] $map
            Invoke-ExovanceSafeMsiAndPriority -Device $d -AssignedCores $map[$d]
        }
        Assert-True (($writes -join ',') -eq 'clear integrated,assign discrete 0x0000000000005000,MSI discrete 1 True,priority discrete 3') "Unexpected GPU writes: $writes"
    }
    $sole=New-ExovanceGpuActions @($igpu) -CommonPair @(2,4)
    Assert-True ($sole[$igpu].Mode -eq 'Assign') 'A sole integrated GPU was reset.'
    $missing=New-ExovanceGpuActions @($gpu) -ReservedPairs @{}
    Assert-True ($missing[$gpu].Mode -eq 'Keep') 'A new allocation was invented after Dual-CCD preview.'
    Assert-True ((New-ExovanceGpuActions -Gpus @()).Count -eq 0) 'Empty GPU list fabricated a plan.'
}
Test-Case 'Reset uses only previewed overrides, including zero and live kernel settings' {
    $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Invoke-ExovanceResetToWindowsDefaults'},$true)
    . ([scriptblock]::Create($fn.Extent.Text))
    $savedDevices=$script:deviceList
    $savedCli=$script:CLIMode
    $fixture=@{Choice='No'; Confirm=$true; Preview=$null; Plan=$null; Empty=$false}
    function Show-DarkMessageBox { param($Message,$Title,$Buttons,$Icon) if($Buttons){return $fixture.Choice}; return 1 }
    function Get-RelativeRegistryPath { param($Path) $Path }
    function Get-ExovanceRegistryState {
        param($RegistryPath,$Name)
        $state=[pscustomobject]@{Name=$Name;Present=$false;Kind=$null;Value=$null}
        if ($fixture.Empty) {return $state}
        if ($Name -eq 'ReservedCpuSets' -and $RegistryPath.EndsWith('\kernel')) {
            $state.Kind='Binary'; $state.Value=[byte[]]::new(8)
        } elseif ($Name -eq 'DevicePolicy' -and $RegistryPath.StartsWith('GPU\')) {
            $state.Kind='DWord'; $state.Value=0
        } elseif ($Name -eq '*NumRssQueues' -and $RegistryPath -in @('CLASS','CX')) {
            $state.Kind='String'; $state.Value='4'
        }
        $state.Present=($null -ne $state.Kind)
        return $state
    }
    function Show-ExovancePlanPreviewDialog {
        param($Title,$Summary,$Changes,$Warnings,$Owner)
        $fixture.Preview=$Changes
        return $fixture.Confirm
    }
    function Invoke-ExovanceRestorePlan {
        param($Plan)
        $fixture.Plan=$Plan
        throw 'Stop at mocked write boundary'
    }
    try {
        $script:CLIMode=$false
        $script:deviceList=@(
            [pscustomobject]@{Category='PCI'; RegistryPath='GPU'; DisplayName='GPU'}
            [pscustomobject]@{Category='PCI'; RegistryPath='GPU'; DisplayName='Same instance'}
            [pscustomobject]@{Category='Network'; Role='NDIS'; RegistryPath='CLASS'; ConfigPath='HKLM:\SYSTEM\CurrentControlSet\Enum\PCI\VEN_1234&DEV_5678\1'; DisplayName='Ethernet'}
            [pscustomobject]@{Category='Network'; Role='NetAdapterCx'; RegistryPath='CX'; ConfigPath='HKLM:\SYSTEM\CurrentControlSet\Enum\PCI\VEN_1234&DEV_5678\2'; DisplayName='Realtek'}
        )
        $fixture.Choice='None'
        Assert-True (-not (Invoke-ExovanceResetToWindowsDefaults) -and $null -eq $fixture.Preview) 'Closing backup prompt did not cancel reset.'
        $fixture.Choice='No'; $fixture.Empty=$true
        Assert-True (-not (Invoke-ExovanceResetToWindowsDefaults) -and $null -eq $fixture.Preview) 'Absent values must leave reset empty.'
        $fixture.Empty=$false; $fixture.Confirm=$false
        Assert-True (-not (Invoke-ExovanceResetToWindowsDefaults) -and $null -eq $fixture.Plan) 'Cancelled reset reached write phase.'
        $fixture.Confirm=$true
        try { Invoke-ExovanceResetToWindowsDefaults } catch { if ($_.Exception.Message -ne 'Stop at mocked write boundary') {throw} }
        Assert-True ($fixture.Preview.Count -eq 3 -and $fixture.Plan.Count -eq 3) 'Duplicate, omitted or unpreviewed reset target.'
        Assert-True (($fixture.Preview.Before -join '|') -eq 'DevicePolicy=0|*NumRssQueues=4|ReservedCpuSets=0x0') 'Unexpected reset preview.'
        Assert-True (($fixture.Plan.State.Name -join '|') -eq 'DevicePolicy|*NumRssQueues|ReservedCpuSets') 'Unexpected reset writes.'
        Assert-True ($fixture.Plan[1].Path -eq 'CLASS' -and $fixture.Plan[2].Original.Value.Length -eq 8) 'Lost RSS class path or original kernel bytes.'
        foreach ($entry in $fixture.Plan) {
            Assert-True ($entry.Original.Present -and -not $entry.State.Present -and $entry.Original.Name -eq $entry.State.Name) 'Unsafe delete entry.'
        }
    } finally { $script:deviceList=$savedDevices; $script:CLIMode=$savedCli }
}
Test-Case 'Audit keeps identical device names separate and does not invent dedicated cores' {
    $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Get-ExovanceAutoAuditReport'},$true)
    . ([scriptblock]::Create($fn.Extent.Text))
    $oldList=$script:deviceList
    $oldCount=$script:cachedLogicalCount
    $oldMap=$script:PhysicalCoreIdByLogicalProcessor
    try {
        $script:cachedLogicalCount=4
        $script:PhysicalCoreIdByLogicalProcessor=@{0=0;1=0;2=1;3=1}
        $script:deviceList=@(
            [pscustomobject]@{DisplayName='Twin USB';RegistryPath='A';Category='USB';Role='Mouse';MaxPollingHz=8000},
            [pscustomobject]@{DisplayName='Twin USB';RegistryPath='B';Category='USB';Role='Mouse';MaxPollingHz=8000})
        $deviceControls=@{}
        foreach ($i in 0..1) {
            $deviceControls[$script:deviceList[$i]]=@{PolicyCombo=@{SelectedIndex=4};CheckBoxes=@(@{Tag=2+$i;Checked=$true})}
        }
        $health=Get-ExovanceDeviceHealthSnapshot
        $report=Get-ExovanceAutoAuditReport -Devices $script:deviceList -HealthSnapshot $health -UsbPortMap @() -PlatformSnapshot @{} -LogicalCount 4 -PhysicalCount 2 -PCoreIndices @(0..3) -IsDualCcd $false
        $rows=$report.RecommendedCores
        Assert-True (($rows.CurrentCores | Sort-Object) -join ',' -eq 'CPU 2,CPU 3') 'Assignments merged by display name.'
        Assert-True (@($rows | Where-Object { $_.RecommendedCores -eq 'Auto (Windows)' }).Count -eq 1) 'SMT sibling incorrectly advertised as dedicated.'
    } finally {
        $script:deviceList=$oldList
        $script:cachedLogicalCount=$oldCount
        $script:PhysicalCoreIdByLogicalProcessor=$oldMap
    }
}
Test-Case 'Restore handler verifies registry writes and returns one boolean on both outcomes' {
    $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Restore-DeviceSettings'},$true)
    . ([scriptblock]::Create($fn.Extent.Text))
    function Get-RelativeRegistryPath { param($Path) $Path }
    function Show-DarkMessageBox { return 1 }
    function Test-DeviceTweakerBackupJson { return $true }
    function Sync-ExovancePowerControls {}
    function Refresh-DeviceUI {}
    function ConvertFrom-DeviceTweakerBackupJson { return $fixture }
    $deviceList=@([pscustomobject]@{Category='PCI';Role='GPU';RegistryPath='FAKE';DisplayName='GPU'})
    $fixture=[pscustomobject]@{ReservedCpuSets=$null;Devices=@(
        [pscustomobject]@{Category='PCI';RegistryPath='FAKE';'IRQ device policy'=4;'IRQ priority'=3;'IRQ affinity mask'='0x4';MessageLimit=1;MSIEnabled=1})}
    Test-RegistryFixture {
        $script:FailOnWrite=5
        $result=Restore-DeviceSettings (Join-Path $folder 'README.md')
        Assert-True ($result -is [bool] -and -not $result -and $script:Values.Count -eq 0 -and $script:Writes -eq 10) 'Restore did not roll back a late MSI failure.'
        $result=Restore-DeviceSettings (Join-Path $folder 'README.md')
        Assert-True ($result -is [bool] -and $result -and $script:Values.Count -eq 5) 'Successful restore did not return true.'
    }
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
