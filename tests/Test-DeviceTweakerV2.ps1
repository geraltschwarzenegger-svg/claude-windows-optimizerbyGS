# No GUI or system tweaks. Extract actual app functions; mock only registry I/O.
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$folder = Join-Path $repo 'DEVICE-TWEAKER-V2'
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
foreach ($name in @('Set-DeviceAffinity','Clear-DeviceAffinity','CoreMaskFromIndex','Get-AffinityHexForCore','Convert-DeviceTweakerAffinityMaskToUInt64','Get-DeviceTweakerDirectoryCandidates')) {
    $f=@($app.FindAll({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $name},$true))
    Assert-True ($f.Count -eq 1) ('Missing function: '+$name)
    . ([scriptblock]::Create($f[0].Extent.Text))
}

for ($cpu=0; $cpu -lt 64; $cpu++) {
    Test-Case ('64-bit affinity CPU '+$cpu) {
        $bytes = [byte[]]::new(8)
        $bytes[[int][Math]::Floor($cpu/8)] = [byte][Math]::Pow(2,$cpu%8)
        [uint64]$expected = [BitConverter]::ToUInt64($bytes,0)
        Assert-True ((ConvertTo-ExovanceAffinityMask @($cpu)) -eq $expected) 'Wrong mask.'
        Assert-True ((CoreMaskFromIndex $cpu) -eq $expected.ToString('X16')) 'App mask helper differs.'
        Assert-True ((Get-AffinityHexForCore $cpu 64) -eq $expected.ToString('X16')) 'App formatting helper differs.'
    }
}
Test-Case 'affinity rejects processors outside one group' {
    Assert-Throws { ConvertTo-ExovanceAffinityMask @(-1) }
    Assert-Throws { ConvertTo-ExovanceAffinityMask @(64) }
    Assert-True ((ConvertTo-ExovanceAffinityMask @(0,31,32,63)) -eq [Convert]::ToUInt64('8000000180000001',16)) 'Combined mask incorrect.'
}
Test-Case 'multiple processor groups are rejected before changes' {
    Assert-ExovanceProcessorGroups 1
    Assert-Throws { Assert-ExovanceProcessorGroups 2 }
    Assert-Throws { Assert-ExovanceProcessorGroups 0 }
}
Test-Case 'RSS follows actual physical core mapping instead of uniform SMT arithmetic' {
    $plan = Get-ExovanceRssPlan 1 3 8 @{0=0;1=0;2=1;3=2;4=2;5=3;6=4;7=4}
    Assert-True (($plan.Processors -join ',') -eq '1,2,3' -and $plan.MaxProcessor -eq 3) 'Incorrect heterogeneous topology plan.'
    $plan = Get-ExovanceRssPlan 4 2 16 @{4=2;5=2;6=3;7=3}
    Assert-True (($plan.Processors -join ',') -eq '4,6' -and $plan.MaxProcessor -eq 6) 'RSS upper bound must include the second processor.'
}
Test-Case 'RSS rejects overflow, missing processors and empty queue selection before writes' {
    Assert-Throws { Get-ExovanceRssPlan 15 2 16 @{} }
    Assert-Throws { Get-ExovanceRssPlan 0 0 16 @{} }
    Assert-Throws { Get-ExovanceRssPlan 64 1 64 @{} }
    Assert-Throws { Get-ExovanceRssPlan 0 1 65 @{} }
    $last = Get-ExovanceRssPlan 63 1 64 @{}
    Assert-True ($last.MaxProcessor -eq 63) 'Last valid processor rejected.'
}

Test-Case 'Happ Wintun and unknown or non-PCI NICs cannot enter any write plan' {
    $physical=[pscustomobject]@{Category='Network';Role='NetAdapterCx';DisplayName='Realtek RTL8111';ConfigPath='HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Enum\PCI\VEN_10EC&DEV_8168\123'}
    $vpn=[pscustomobject]@{Category='Network';Role='NDIS';DisplayName='Happ Tunnel';ConfigPath='HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Enum\SWD\WINTUN\123'}
    $gpu=[pscustomobject]@{Category='PCI';Role='GPU';DisplayName='RTX 4060'}
    Assert-True (Test-ExovanceNetworkWritable $physical) 'Physical NetAdapterCx rejected.'
    Assert-True (-not (Test-ExovanceNetworkWritable $vpn)) 'Wintun accepted.'
    foreach($path in @('ROOT\NET\0001','VMBUS\123','USB\VID_1234&PID_1234\1','')) {
        $unknown=[pscustomobject]@{Category='Network';DisplayName='Realtek RTL8111';PNPID=$path}
        Assert-True (-not (Test-ExovanceNetworkWritable $unknown)) ('Name spoof accepted: '+$path)
    }
    $conflict=[pscustomobject]@{Category='Network';PNPID='PCI\VEN_10EC&DEV_8168\123';ConfigPath=$vpn.ConfigPath}
    Assert-True (-not (Test-ExovanceNetworkWritable $conflict)) 'Conflicting virtual path accepted.'
    $explicitVirtual=[pscustomobject]@{Category='Network';PNPID='PCI\VEN_10EC&DEV_8168\123';HardwareInterface=$false}
    Assert-True (-not (Test-ExovanceNetworkWritable $explicitVirtual)) 'Explicit software interface accepted.'
    $plan=@(Get-ExovanceWritableDevices @($physical,$vpn,$gpu) 6>$null)
    Assert-True ($plan.Count -eq 2 -and $plan -contains $physical -and $plan -contains $gpu -and $plan -notcontains $vpn) 'Write plan contains virtual NIC or loses GPU.'
}
Test-Case 'NDIS mode requires an explicit choice; close, Escape and stale selections cancel' {
    foreach($result in @('Cancel','None','Abort','')) {
        Assert-True ($null -eq (Resolve-ExovanceNdisMode $result 'BOTH')) 'Closing dialog retained stale mode.'
    }
    foreach($mode in @('RSS','IRQ','BOTH')) {
        Assert-True ((Resolve-ExovanceNdisMode OK $mode) -eq $mode) 'Explicit choice lost.'
    }
    Assert-True ($null -eq (Resolve-ExovanceNdisMode OK '')) 'Missing choice accepted.'
}
Test-Case 'virtual-only NDIS does not request an affinity mode' {
    $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Test-ShouldShowNdisAffinityModeDialog'},$true)
    . ([scriptblock]::Create($fn.Extent.Text))
    $script:CLIMode=$false; $script:forceNetAdapterCx=$false; $script:forceNDIS=$false
    $vpn=[pscustomobject]@{Category='Network';Role='NDIS';ConfigPath='HKLM:\SYSTEM\CurrentControlSet\Enum\SWD\WINTUN\123'}
    $nic=[pscustomobject]@{Category='Network';Role='NetAdapterCx';PNPID='PCI\VEN_10EC&DEV_8168\123'}
    Assert-True (-not (Test-ShouldShowNdisAffinityModeDialog @($vpn,$nic))) 'VPN triggered NDIS dialog.'
    $nic.Role='NDIS'
    Assert-True (Test-ShouldShowNdisAffinityModeDialog @($vpn,$nic)) 'Physical NDIS missing dialog.'
}

# Execute actual topology/selector functions from the application, without GUI,
# registry mocks, or replacing the sorting/ranking implementation.
function Test-GpuTopologyFixture {
    param($Fixture)
    foreach($name in @('Get-DeviceTweakerFastIntPropertyValue','ConvertTo-DeviceTweakerFastSortedByIntProperty','ConvertTo-DeviceTweakerFastSortedUniqueIntArray','Get-DeviceTweakerFastPairIntValue','Compare-DeviceTweakerGpuPair','ConvertTo-DeviceTweakerFastSortedGpuPairs','Get-SmtSets','Find-GPUCores','Find-GPUCoresSecret','Add-SecretReason')) {
        $definition=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $name},$true)
        Assert-True ($null -ne $definition) ('Missing actual planner function: '+$name)
        . ([scriptblock]::Create($definition.Extent.Text))
    }
    $script:cppcEnabled=[bool]$Fixture.Cppc
    $script:cppcRatings=if($Fixture.Ratings){$Fixture.Ratings}else{@{}}
    $script:PhysicalCoreTopology=@($Fixture.Units | ForEach-Object { [pscustomobject]@{Id=$_.Id;LogicalProcessors=$_.Cores} })
    $sets=@(Get-SmtSets -logicalCount $Fixture.LogicalCount -pCores $Fixture.PCores)
    foreach($selector in @('Find-GPUCores','Find-GPUCoresSecret')) {
        $usedCores=@{}
        foreach($cpu in $Fixture.UsedCores){$usedCores[[int]$cpu]=$true}
        $usedSets=@{}
        foreach($unit in $Fixture.UsedUnits){$usedSets[[int]$unit]=$true}
        $result=& $selector -pCoreIndicesParam $Fixture.PCores -smtSetsParam $sets -htEnabledParam $Fixture.Ht -usedCoresRef ([ref]$usedCores) -usedSmtSetsRef ([ref]$usedSets)
        if($null -eq $Fixture.Expected) {
            Assert-True ($null -eq $result) ($selector+' fabricated a GPU pair when no eligible pair exists.')
        } else {
            Assert-True (($result.Cores -join ',') -eq ($Fixture.Expected -join ',')) ($selector+' selected unexpected CPUs: '+($result.Cores -join ','))
            Assert-True (@($result.Cores | Select-Object -Unique).Count -eq 2) 'Duplicate GPU processors.'
            Assert-True (@($result.Cores | Where-Object {$Fixture.PCores -notcontains $_ -or $Fixture.UsedCores -contains $_}).Count -eq 0) 'GPU escaped the candidate partition or used a reserved CPU.'
            if($Fixture.Ht) { Assert-True (@($result.SmtIds | Select-Object -Unique).Count -eq 2) 'GPU selected two siblings of one physical core.' }
        }
    }
}
$pairedUnits=@(for($i=0;$i -lt 8;$i++){@{Id=$i;Cores=@((2*$i),(2*$i+1))}})
$splitUnits=@(for($i=0;$i -lt 8;$i++){@{Id=$i;Cores=@($i,($i+8))}})
$gpuFixtures=@(
    @{Name='SMT pairs 0/1 and 2/3';LogicalCount=16;PCores=@(0..15);Ht=$true;Units=$pairedUnits;Expected=@(12,14)},
    @{Name='SMT siblings numbered 0/8 and 1/9';LogicalCount=16;PCores=@(0..15);Ht=$true;Units=$splitUnits;Expected=@(6,7)},
    @{Name='SMT disabled';LogicalCount=8;PCores=@(0..7);Ht=$false;Units=@(0..7|ForEach-Object {@{Id=$_;Cores=@($_)}});Expected=@(6,7)},
    @{Name='hybrid CPU keeps GPU inside supplied P-core candidates';LogicalCount=16;PCores=@(0..7);Ht=$true;Units=$pairedUnits[0..3];Expected=@(4,6)},
    @{Name='a reserved SMT sibling excludes its whole physical core';LogicalCount=16;PCores=@(0..15);Ht=$true;Units=$pairedUnits;UsedCores=@(13);Expected=@(8,10)},
    @{Name='explicit physical-unit reservation is respected';LogicalCount=16;PCores=@(0..15);Ht=$true;Units=$pairedUnits;UsedUnits=@(6);Expected=@(8,10)},
    @{Name='selected CCD partition has CPU numbers above 15';LogicalCount=24;PCores=@(16..23);Ht=$true;Units=@(for($i=8;$i -lt 12;$i++){@{Id=$i;Cores=@((2*$i),(2*$i+1))}});Expected=@(20,22)},
    @{Name='too few eligible physical cores';LogicalCount=4;PCores=@(0..3);Ht=$true;Units=$pairedUnits[0..1];Expected=$null},
    @{Name='CPPC ranks supplied pairs without imposing fixed CPU numbers';LogicalCount=8;PCores=@(0..7);Ht=$true;Units=$pairedUnits[0..3];Cppc=$true;Ratings=@{0=1;1=1;2=1;3=1;4=100;5=100;6=90;7=90};Expected=@(4,6)}
)
foreach($fixture in $gpuFixtures) {
    Test-Case ('actual GPU topology selectors: '+$fixture.Name) { Test-GpuTopologyFixture $fixture }
}

# Mock boundary keeps real plan, snapshot, rollback, and app affinity functions intact.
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
        param($RegistryPath,$State)
        $script:Writes++
        if($script:Writes -eq $script:FailOnWrite){throw 'Simulated access denied'}
        if($State.Present){$script:Values[$State.Name]=[pscustomobject]@{Name=$State.Name;Present=$true;Kind=$State.Kind;Value=$State.Value}}
        else{$script:Values.Remove($State.Name)}
    }
    & $FixtureBody
}
Test-Case 'actual app writes a little-endian mask and SpecCPU DWORD policy' {
    Test-RegistryFixture {
        $script:cachedLogicalCount=64
        Assert-True (Set-DeviceAffinity 'HKLM:\FAKE' '8000000100000000') 'Affinity write failed.'
        $state=$script:Values['AssignmentSetOverride']
        Assert-True ($state.Kind -eq 'Binary' -and [BitConverter]::ToString($state.Value) -eq '00-00-00-00-01-00-00-80') 'Wrong registry byte representation.'
        Assert-True ($script:Values['DevicePolicy'].Kind -eq 'DWord' -and $script:Values['DevicePolicy'].Value -eq 4) 'Wrong policy.'
    }
}
Test-Case 'out-of-topology affinity is rejected before registry writes' {
    Test-RegistryFixture {
        Assert-True (-not (Set-DeviceAffinity 'HKLM:\FAKE' '10000')) 'CPU 16 should be invalid on a 16-CPU topology.'
        Assert-True ($script:Writes -eq 0) 'Invalid topology mask wrote registry values.'
        Assert-ExovanceAffinityMask -Mask ([uint64]::MaxValue) -LogicalCount 64
        foreach($case in @(@(1,'1'),@(31,'7FFFFFFF'),@(32,'FFFFFFFF'),@(63,'7FFFFFFFFFFFFFFF'))) {
            Assert-ExovanceAffinityMask -Mask ([Convert]::ToUInt64($case[1],16)) -LogicalCount $case[0]
            Assert-Throws { Assert-ExovanceAffinityMask -Mask ([uint64]1 -shl $case[0]) -LogicalCount $case[0] }
        }
    }
}
Test-Case 'empty affinity actually deletes the override and resets policy' {
    Test-RegistryFixture {
        $null=Set-DeviceAffinity 'HKLM:\FAKE' '1'
        Assert-True (Set-DeviceAffinity 'HKLM:\FAKE' '0x0') 'Reset failed.'
        Assert-True (-not $script:Values.ContainsKey('AssignmentSetOverride')) 'Stale affinity retained.'
        Assert-True ($script:Values['DevicePolicy'].Value -eq 0) 'Policy still SpecCPU.'
    }
}
Test-Case 'write failure prevents a false success summary even when caller ignores bool' {
    Test-RegistryFixture {
        $script:FailOnWrite=1
        Assert-True (-not (Set-DeviceAffinity 'HKLM:\FAKE' '1')) 'False affinity success.'
        Assert-Throws { Assert-ExovanceWritesSucceeded }
        Reset-ExovanceWriteFailures
        Assert-ExovanceWritesSucceeded
    }
}
Test-Case 'RSS writes correct range and preserves NUMA preference' {
    Test-RegistryFixture {
        $script:Values['*NumaNodeId']=[pscustomobject]@{Name='*NumaNodeId';Present=$true;Kind='DWord';Value=2}
        $p=Set-ExovanceRssConfiguration 'HKLM:\FAKE' 4 2
        Assert-True ($script:Values['*RssMaxProcNumber'].Value -eq '6') 'Range ends at base.'
        Assert-True ($script:Values['*MaxRssProcessors'].Value -eq '2') 'Wrong processor count.'
        Assert-True ($script:Values['*NumaNodeId'].Value -eq 2 -and $script:Values['*NumaNodeId'].Kind -eq 'DWord') 'NUMA preference overwritten.'
        Assert-ExovanceWritesSucceeded
    }
}
Test-Case 'RSS backup roundtrip preserves types, values and absence through JSON' {
    Test-RegistryFixture {
        $script:Values['*RssBaseProcNumber']=[pscustomobject]@{Name='*RssBaseProcNumber';Present=$true;Kind='DWord';Value=2}
        $script:Values['*NumaNodeId']=[pscustomobject]@{Name='*NumaNodeId';Present=$true;Kind='String';Value='-1'}
        $snapshot=@(Get-ExovanceRssSnapshot 'HKLM:\FAKE')
        $json=ConvertTo-Json -InputObject $snapshot -Depth 8
        # WinPS 5.1 emits a top-level JSON array as one pipeline object;
        # PS 7 enumerates it. Direct assignment preserves its seven entries in both.
        $restored=ConvertFrom-Json -InputObject $json
        Assert-True ($restored.Count -eq 7) 'Top-level JSON lost RSS entries.'
        # Exercise the application's actual nested Devices/ExovanceRss schema too.
        $documentJson=ConvertTo-Json -InputObject ([pscustomobject]@{Devices=@([pscustomobject]@{ExovanceRss=$snapshot})}) -Depth 10
        $document=ConvertFrom-Json -InputObject $documentJson
        $restored=@($document.Devices[0].ExovanceRss)
        Assert-True ($restored.Count -eq 7) 'Full backup JSON lost RSS entries.'
        $null=Set-ExovanceRssConfiguration 'HKLM:\FAKE' 4 2
        Restore-ExovanceRssSnapshot 'HKLM:\FAKE' $restored
        Assert-True ($script:Values.Count -eq 2) 'Previously absent values were not removed.'
        Assert-True ($script:Values['*RssBaseProcNumber'].Kind -eq 'DWord' -and $script:Values['*RssBaseProcNumber'].Value -eq 2) 'Original type/value lost.'
        Assert-True ($script:Values['*NumaNodeId'].Value -eq '-1') 'Original special driver default lost.'
    }
}
Test-Case 'RSS partial write failure rolls back the complete snapshot' {
    Test-RegistryFixture {
        $script:Values['*NumRssQueues']=[pscustomobject]@{Name='*NumRssQueues';Present=$true;Kind='String';Value='8'}
        $script:FailOnWrite=3
        Assert-Throws { Set-ExovanceRssConfiguration 'HKLM:\FAKE' 4 2 }
        Assert-True ($script:Values.Count -eq 1 -and $script:Values['*NumRssQueues'].Value -eq '8') 'Partial RSS writes were left behind.'
        Assert-Throws { Assert-ExovanceWritesSucceeded }
    }
}
Test-Case 'invalid RSS range and Balanced profile cause zero writes' {
    Test-RegistryFixture {
        Assert-Throws { Set-ExovanceRssConfiguration 'HKLM:\FAKE' 15 2 }
        Assert-True ($script:Writes -eq 0) 'Invalid range wrote settings.'
        $script:Values['*RSSProfile']=[pscustomobject]@{Name='*RSSProfile';Present=$true;Kind='String';Value='6'}
        Assert-Throws { Set-ExovanceRssConfiguration 'HKLM:\FAKE' 4 1 }
        Assert-True ($script:Writes -eq 0) 'Balanced driver profile was overridden.'
    }
}
Test-Case 'incomplete or foreign RSS snapshot is rejected before any write' {
    Test-RegistryFixture {
        Assert-Throws { Restore-ExovanceRssSnapshot 'HKLM:\FAKE' @() }
        $bad=@(Get-ExovanceRssSnapshot 'HKLM:\FAKE')
        $bad[0].Name='ForeignSetting'
        Assert-Throws { Restore-ExovanceRssSnapshot 'HKLM:\FAKE' $bad }
        Assert-True ($script:Writes -eq 0) 'Invalid backup wrote settings.'
    }
}
Test-Case 'original source is unchanged and v2 never ships another PCs backup/logs' {
    $original=Join-Path $repo 'DEVICE-TWEAKER/DEVICE-TWEAKER-UPDATE-2026-LLG-X-LLC-UPDATED.ps1'
    Assert-True ((Get-FileHash $original -Algorithm SHA256).Hash -eq 'B5D1E620A7574F26DDA8F7641372B6B47EABB26E9C9C57202A780632A65457A9') 'Original modified.'
    Assert-True (-not (Test-Path (Join-Path $folder 'exovance_v2_device_settings_backup.json'))) 'Backup should not be bundled.'
    Assert-True (-not (Test-Path (Join-Path $folder 'device_settings_backup.json'))) 'Original backup was copied.'
    $script:cachedScriptDir=$folder
    Assert-True (@(Get-DeviceTweakerDirectoryCandidates).Count -eq 1 -and @(Get-DeviceTweakerDirectoryCandidates)[0] -eq $folder) 'Backup lookup escapes v2 folder.'
}
Test-Case 'branding, companion separation and full RSS backup are wired into the app' {
    Assert-True ($source.Contains('EXOVANCE') -and $source.Contains('ALTERNATE PLAN')) 'New branding missing.'
    Assert-True (-not $source.Contains('"LLG"')) 'Legacy dialog monogram remains.'
    Assert-True (-not ($source -match 'boosty\.to|BEYOND PERFORMANCE|BYND_PERF|SECRET-TWEAK -')) 'Promotional header remains.'
    Assert-True (-not $source.Contains('forceGpuLogical8And10') -and -not $source.Contains('Test-GpuLogical8And10Override')) 'Fixed GPU CPU numbers remain.'
    Assert-True (-not $source.Contains('Enable-HardwareAcceleratedGpuScheduling')) 'Alternate Plan still forces HAGS.'
    Assert-True ($source.Contains("['ExovanceRss'] = @(Get-ExovanceRssSnapshot")) 'Full RSS backup not wired.'
    Assert-True ($source.Contains('Restore-ExovanceRssSnapshot -RegistryPath $matchingDevice.RegistryPath')) 'Full RSS restore not wired.'
    $calls=@($app.FindAll({param($n) $n -is [Management.Automation.Language.CommandAst] -and $n.GetCommandName() -eq 'Set-ExovanceRssConfiguration'},$true))
    Assert-True ($calls.Count -eq 5) 'Manual/Auto/Alternate RSS branches not centralized.'
    Assert-True (-not ($source -match '(?<!\])\b1 -shl \$(?:assignmentCore|coreIndex|secretGroupCore|ecore|core|c)\b')) 'Int32 logical-processor shift remains.'
    Assert-True (-not $source.Contains('non-CPPC/non-E-core/single-CCD role priority')) 'Removed Core 0 forced-assignment block reappeared.'
    Assert-True ($source.Contains('-PreserveMessageLimit')) 'Safe MSI message-limit preservation missing.'
    Assert-True ($source.Contains('Show-ExovancePlanPreviewDialog') -and $source.Contains('Show-ExovanceCoreMapDialog')) 'Plan Preview or Core Map missing.'
    Assert-True ($source.Contains('Invoke-ExovanceResetToWindowsDefaults')) 'Reset to Windows Defaults missing.'
}
Test-Case 'MSI message limit validator accepts valid bounds and rejects malformed values' {
    $r0 = Resolve-ExovanceMsiLimit ''
    Assert-True ($r0.Valid -and $null -eq $r0.Value) 'Empty limit should mean Unlimited.'
    $rU = Resolve-ExovanceMsiLimit 'Unlimited'
    Assert-True ($rU.Valid -and $null -eq $rU.Value) 'Unlimited text should map to null.'
    $rZ = Resolve-ExovanceMsiLimit '0'
    Assert-True ($rZ.Valid -and $null -eq $rZ.Value) 'Zero should map to null (Unlimited).'
    $r16 = Resolve-ExovanceMsiLimit '16'
    Assert-True ($r16.Valid -and $r16.Value -eq 16) 'Valid limit 16 rejected.'
    $rMax = Resolve-ExovanceMsiLimit '2048'
    Assert-True ($rMax.Valid -and $rMax.Value -eq 2048) 'Valid limit 2048 rejected.'
    foreach ($bad in @('abc', '-5', '2049', '99999', '16.5')) {
        $rb = Resolve-ExovanceMsiLimit $bad
        Assert-True (-not $rb.Valid) ("Invalid MSI limit '$bad' was accepted.")
    }
}
Test-Case 'affinity mask CPU decoder and policy display names cover 64-bit masks' {
    $cpus = @(Get-ExovanceAffinityCpuList -HexMask '0x8000000000000005' -LogicalCount 64)
    Assert-True (($cpus -join ',') -eq '0,2,63') ('Unexpected 64-bit CPU decode: ' + ($cpus -join ','))
    $numCpus = @(Get-ExovanceAffinityCpuList -MaskValue 16 -LogicalCount 64)
    Assert-True (($numCpus -join ',') -eq '4') ('Numeric mask 16 should decode to CPU 4, got: ' + ($numCpus -join ','))
    Assert-True ((Get-ExovancePolicyDisplayName 0) -eq 'MachineDefault (0)') 'Policy 0 label wrong.'
    Assert-True ((Get-ExovancePolicyDisplayName 4) -eq 'SpecCPU (4)') 'Policy 4 label wrong.'
    Assert-True ((Get-ExovancePolicyDisplayName '') -eq 'Default') 'Empty policy should return Default.'
}
Test-Case 'USB polling rate detector parses numeric properties as well as 2K/4K/8K and Hz tags' {
    $fn = $app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Get-ExovanceUsbPollingHz'}, $true)
    . ([scriptblock]::Create($fn.Extent.Text))
    Assert-True ((Get-ExovanceUsbPollingHz ([pscustomobject]@{ DisplayName = 'USB'; MaxMousePollingHz = 4000 })) -eq 4000) 'Numeric polling property failed.'
    Assert-True ((Get-ExovanceUsbPollingHz ([pscustomobject]@{ DisplayName = 'CPU USB Controller (Roles - Mouse 8K)' })) -eq 8000) '8K tag failed.'
    Assert-True ((Get-ExovanceUsbPollingHz ([pscustomobject]@{ DisplayName = 'Chipset USB (Mouse 2K / KB 1K)' })) -eq 2000) '2K/1K max tag failed.'
    Assert-True ((Get-ExovanceUsbPollingHz ([pscustomobject]@{ DisplayName = 'USB Mouse 4000Hz' })) -eq 4000) '4000Hz tag failed.'
}
Test-Case 'PCI HDA Audio protection covers Audio, AudioGPU and IsHdaController without affecting GPUs' {
    $fn = $app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Test-ExovanceProtectedPciAudio'}, $true)
    . ([scriptblock]::Create($fn.Extent.Text))
    Assert-True (Test-ExovanceProtectedPciAudio ([pscustomobject]@{ Category = 'PCI'; Role = 'Audio' })) 'PCI Audio not protected.'
    Assert-True (Test-ExovanceProtectedPciAudio ([pscustomobject]@{ Category = 'PCI'; Role = 'AudioGPU' })) 'PCI AudioGPU (HDMI/DP HDA) not protected.'
    Assert-True (Test-ExovanceProtectedPciAudio ([pscustomobject]@{ Category = 'PCI'; Role = 'Other'; IsHdaController = $true })) 'IsHdaController not protected.'
    Assert-True (-not (Test-ExovanceProtectedPciAudio ([pscustomobject]@{ Category = 'PCI'; Role = 'GPU' }))) 'GPU falsely treated as PCI Audio.'
}
Test-Case 'ReservedCpuSets planner never locks P-cores or V-Cache CCD0 without external manager' {
    $fn = $app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Get-SecretOptimizationReservedCpuSetsPlan'}, $true)
    Assert-True ($null -ne $fn) 'Get-SecretOptimizationReservedCpuSetsPlan missing.'
    . ([scriptblock]::Create($fn.Extent.Text))
    function ConvertTo-DeviceTweakerFastSortedUniqueIntArray { param($a,$min=0,$max=63) return @($a | ForEach-Object { [int]$_ } | Where-Object { $_ -ge $min -and $_ -le $max } | Sort-Object -Unique) }
    $script:IsDualCCDCpu = $true
    $ccdSel = [pscustomobject]@{ PreferredCCD = 0; DeviceCCD = 1; PreferredCores = @(0..15); DeviceCores = @(16..31) }
    $safePlan = Get-SecretOptimizationReservedCpuSetsPlan -LogicalCount 32 -AllPCores @(0..31) -AllECores @() -CcdSelection $ccdSel
    Assert-True (-not $safePlan.ShouldApply -and $safePlan.ReservedCores.Count -eq 0) 'Default Alternate Plan must not reserve Preferred CCD0 without SecretTweak.exe.'
    $extPlan = Get-SecretOptimizationReservedCpuSetsPlan -LogicalCount 32 -AllPCores @(0..31) -AllECores @() -CcdSelection $ccdSel -HasSecretTweakExe $true
    Assert-True ($extPlan.ShouldApply -and ($extPlan.ReservedCores -contains 0) -and -not ($extPlan.ReservedCores -contains 16)) 'Explicit external-manager plan did not reserve preferred CCD0.'
    $script:IsDualCCDCpu = $false
}
Test-Case '3-tier hybrid E-core splitter separates Ring E-cores from off-ring LP-E cores' {
    $fn = $app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Split-ExovanceECoreTiers'}, $true)
    Assert-True ($null -ne $fn) 'Split-ExovanceECoreTiers missing.'
    . ([scriptblock]::Create($fn.Extent.Text))
    function ConvertTo-DeviceTweakerFastSortedUniqueIntArray { param($a) return @($a | ForEach-Object { [int]$_ } | Sort-Object -Unique) }
    $global:coreEfficiencyMap = @{ 0=2; 1=2; 2=2; 3=2; 4=1; 5=1; 6=1; 7=1; 8=0; 9=0 }
    $tiers = Split-ExovanceECoreTiers -ECoreIndices @(4,5,6,7,8,9)
    Assert-True ((($tiers.RingE) -join ',') -eq '4,5,6,7') ('RingE mismatch: ' + (($tiers.RingE) -join ','))
    Assert-True ((($tiers.LpE) -join ',') -eq '8,9') ('LpE mismatch: ' + (($tiers.LpE) -join ','))
}
Test-Case 'tiered IRQ priority assigns High only to GPU and Mouse/Controller USB' {
    $fnR = $app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Get-AutoOptRoles'}, $true)
    $fnP = $app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Get-ExovanceRecommendedPriority'}, $true)
    . ([scriptblock]::Create($fnR.Extent.Text))
    . ([scriptblock]::Create($fnP.Extent.Text))
    Assert-True ((Get-ExovanceRecommendedPriority ([pscustomobject]@{Category='PCI';Role='GPU';Roles=@('GPU')})) -eq 3) 'GPU should be High priority.'
    Assert-True ((Get-ExovanceRecommendedPriority ([pscustomobject]@{Category='USB';Role='';Roles=@('Mouse')})) -eq 3) 'Mouse USB should be High priority.'
    Assert-True ((Get-ExovanceRecommendedPriority ([pscustomobject]@{Category='USB';Role='';Roles=@('Controller')})) -eq 3) 'Controller USB should be High priority.'
    Assert-True ((Get-ExovanceRecommendedPriority ([pscustomobject]@{Category='USB';Role='';Roles=@('Keyboard')})) -eq 2) 'Keyboard USB should be Normal priority.'
    Assert-True ((Get-ExovanceRecommendedPriority ([pscustomobject]@{Category='Network';Role='NDIS';Roles=@('NIC')})) -eq 2) 'NIC should be Normal priority.'
    Assert-True ((Get-ExovanceRecommendedPriority ([pscustomobject]@{Category='PCI';Role='Audio';Roles=@('Audio')})) -eq 2) 'PCI Audio should be Normal priority.'
}
Test-Case 'GPU selector refuses to pair two SMT siblings of a single physical core' {
    Test-GpuTopologyFixture 'single SMT physical core cannot supply two distinct GPU cores' -PCores @(2,3) -SmtSets @(
        @{ Id = 1; Cores = @(2,3) }
    ) -Ht $true -Expected $null
}
Test-Case 'actual window icon embeds the Exovance asset with small and large frames' {
    $assignment=$app.Find({param($n) $n -is [Management.Automation.Language.AssignmentStatementAst] -and $n.Left.Extent.Text -eq '$base64Icon'},$true)
    $script:ExovanceIconBytes=[Convert]::FromBase64String($assignment.Right.Expression.Value)
    $asset=[IO.File]::ReadAllBytes((Join-Path $folder 'Exovance.ico'))
    Assert-True ([Convert]::ToBase64String($script:ExovanceIconBytes) -eq [Convert]::ToBase64String($asset)) 'Application still embeds a different icon.'
    Assert-True ([BitConverter]::ToUInt16($asset,0) -eq 0 -and [BitConverter]::ToUInt16($asset,2) -eq 1) 'Asset is not a Windows ICO.'
    $count=[BitConverter]::ToUInt16($asset,4)
    $sizes=@()
    for($i=0;$i -lt $count;$i++) {
        $entry=6+16*$i
        $size=if($asset[$entry] -eq 0){256}else{[int]$asset[$entry]}
        $sizes+=$size
        $length=[BitConverter]::ToUInt32($asset,$entry+8)
        $offset=[BitConverter]::ToUInt32($asset,$entry+12)
        Assert-True ($length -gt 0 -and $offset -ge 6+16*$count -and ([long]$offset+$length) -le $asset.Length) 'Invalid icon frame bounds.'
    }
    foreach($size in @(16,20,24,32,48,64,256)) { Assert-True ($sizes -contains $size) ('Missing icon size: '+$size) }
    Assert-True ($source.Contains('$form.Icon = $icon')) 'Icon not assigned to application window.'
}
Test-Case 'main menu includes separate v2 and original launch paths' {
    $cmd=[IO.File]::ReadAllText((Join-Path $repo 'Low-Latency-Corp-Menu_v2.cmd'))
    Assert-True ($cmd.Contains('Launch Exovance v2') -and $cmd.Contains('Launch original Device Tweaker')) 'Missing launch choices.'
    Assert-True ($cmd.Contains("'DEVICE-TWEAKER-V2\RUN-EXOVANCE-V2.bat'")) 'Wrong v2 launcher path.'
}
# In Windows, compile all embedded C# without starting its WinForms application.
if ([Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT) {
    Test-Case 'Windows launcher check works from a path with spaces without starting GUI' {
        $fixture=Join-Path ([IO.Path]::GetTempPath()) ('Exovance install '+[guid]::NewGuid().ToString('N'))
        $null=New-Item -ItemType Directory -Path $fixture
        try {
            foreach($file in @('RUN-EXOVANCE-V2.bat','Exovance-DeviceTweaker-v2.ps1','Exovance.Core.ps1')) {
                Copy-Item -LiteralPath (Join-Path $folder $file) -Destination $fixture
            }
            $launcher=Join-Path $fixture 'RUN-EXOVANCE-V2.bat'
            # Match Invoke-ExternalBatchLauncher: PowerShell handles BAT paths
            # with spaces directly; an extra cmd /c layer double-quotes on WinPS.
            $output=@(& $launcher /check 2>&1)
            Assert-True ($LASTEXITCODE -eq 0) ('Launcher check failed: '+($output -join "`n"))
            Assert-True (($output -join "`n").Contains('PASS: Exovance v2 syntax')) 'No check result.'
            Assert-True (-not (Test-Path (Join-Path $fixture 'logs'))) 'Check initialized application logs.'
        } finally { Remove-Item -LiteralPath $fixture -Recurse -Force }
    }
    Test-Case 'full embedded WinForms C# compiles on Windows' {
        $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Add-DeviceTweakerMergedTypesFromSource'},$true)
        . ([scriptblock]::Create($fn.Extent.Text))
        function Test-DeviceTweakerMergedTypesAvailable { return $false }
        Add-Type -AssemblyName System.Windows.Forms,System.Drawing,System.Management
        Add-DeviceTweakerMergedTypesFromSource -CacheAssemblyPath $null
        Assert-True ($null -ne ('DeviceTweakerFormFactory' -as [type])) 'Embedded C# types missing.'
    }
    Test-Case 'Auto and Alternate cancellation executes no optimization or registry writes' {
        $fn=$app.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Test-ShouldShowNdisAffinityModeDialog'},$true)
        . ([scriptblock]::Create($fn.Extent.Text))
        function Enter-DeviceTweakerUiAction { param($Name,$Button) return $true }
        function Exit-DeviceTweakerUiAction { $script:Exited++ }
        function Show-DarkMessageBox {
            param($Message,$Title,$Buttons,$Icon)
            $script:Prompts++
            if ($Buttons -eq 'YesNo') { return [System.Windows.Forms.DialogResult]::Yes }
            return [System.Windows.Forms.DialogResult]::No
        }
        function Show-NdisAffinityModeDialog {
            param($Title,$Prompt,$InitialMode,$Owner)
            Assert-True ($deviceList.Count -eq 1 -and $deviceList[0].PNPID -like 'PCI*') 'Virtual NIC reached mode dialog.'
            $script:ModePrompts++
            return $null
        }
        function Get-PhysicalCoreCount { throw 'Cancellation reached optimization.' }
        $script:CLIMode=$false; $script:forceNetAdapterCx=$false; $script:forceNDIS=$false
        $this=[pscustomobject]@{}
        $this | Add-Member ScriptMethod FindForm { return $null }
        foreach($buttonName in @('$btnAutoOpt','$btnSecretOpt')) {
            $script:Prompts=0; $script:ModePrompts=0; $script:Exited=0
            $deviceList=@(
                [pscustomobject]@{Category='Network';Role='NDIS';PNPID='PCI\VEN_10EC&DEV_8168\123'},
                [pscustomobject]@{Category='Network';Role='NDIS';DisplayName='Happ Tunnel';PNPID='SWD\WINTUN\123'}
            )
            $handlers=@($app.FindAll({param($n) $n -is [Management.Automation.Language.InvokeMemberExpressionAst] -and $n.Expression.Extent.Text -eq $buttonName -and $n.Member.Value -eq 'Add_Click'},$true))
            Assert-True ($handlers.Count -eq 1) ('Missing real handler: '+$buttonName)
            $body=$handlers[0].Arguments[0].ScriptBlock.Extent.Text
            & ([scriptblock]::Create($body.Substring(1,$body.Length-2))) 6>$null
            $expectedPrompts = if ($buttonName -eq '$btnSecretOpt') { 3 } else { 2 }
            Assert-True ($script:Prompts -eq $expectedPrompts -and $script:ModePrompts -eq 1 -and $script:Exited -eq 1) 'Cancelled handler continued or skipped finally.'
            Assert-True ($script:ExovanceUiState -eq 'Ready') 'Cancelled action reported applied.'
            Assert-True ($deviceList.Count -eq 2) 'Handler removed VPN from the backup/restore list.'
        }
    }
    Test-Case 'larger native CPU cells fit the actual body font' {
        $fonts=[DeviceTweakerFormFactory]::CreateFontCache($null)
        $grid=New-Object CpuAffinityGrid
        try {
            $grid.Font=$fonts.Font9
            $grid.LogicalCount=16
            Assert-True ($grid.Font.SizeInPoints -ge 11) 'Body font remains too small.'
            Assert-True ($grid.GetCpuBounds(0).Height -ge $grid.Font.Height) 'Large body text clips inside CPU cell.'
            Assert-True ($grid.GetCpuBounds(1).Top -ge $grid.GetCpuBounds(0).Bottom) 'CPU rows overlap.'
        } finally {
            $grid.Dispose()
            foreach($field in $fonts.GetType().GetFields()) { $value=$field.GetValue($fonts); if($value -is [System.IDisposable]){$value.Dispose()} }
        }
    }
    Test-Case 'Windows decodes the embedded Exovance title-bar icon' {
        $stream=[IO.MemoryStream]::new($script:ExovanceIconBytes,$false)
        try {
            $icon=[Drawing.Icon]::new($stream,16,16)
            try {
                $bitmap=$icon.ToBitmap()
                try {
                    Assert-True ($bitmap.Width -eq 16 -and $bitmap.Height -eq 16) 'Small title-bar icon missing.'
                    $mint=0
                    for($y=0;$y -lt 16;$y++) { for($x=0;$x -lt 16;$x++) {
                        $pixel=$bitmap.GetPixel($x,$y)
                        if($pixel.A -gt 128 -and $pixel.G -gt 140 -and $pixel.G -gt $pixel.R+40 -and $pixel.B -gt 100){$mint++}
                    } }
                    Assert-True ($mint -ge 20) 'Decoded icon has no visible Exovance mint symbol.'
                } finally { $bitmap.Dispose() }
            } finally { $icon.Dispose() }
        } finally { $stream.Dispose() }
    }
    Test-Case 'native CPU grid keyboard selection and paint preserve high mask bits' {
        $grid=New-Object CpuAffinityGrid
        $grid.LogicalCount=64
        $grid.Font=New-Object System.Drawing.Font('Segoe UI',9)
        $grid.SetLayoutMetrics(8,8,86,25,0)
        $grid.Size=New-Object System.Drawing.Size(700,210)
        try {
            $method=$grid.GetType().GetMethod('OnKeyDown',[Reflection.BindingFlags]'Instance,NonPublic')
            $null=$method.Invoke($grid,[System.Windows.Forms.KeyEventArgs[]]@((New-Object System.Windows.Forms.KeyEventArgs([System.Windows.Forms.Keys]::End))))
            $null=$method.Invoke($grid,[System.Windows.Forms.KeyEventArgs[]]@((New-Object System.Windows.Forms.KeyEventArgs([System.Windows.Forms.Keys]::Space))))
            Assert-True ($grid.Mask -eq [Convert]::ToUInt64('8000000000000000',16)) 'Keyboard lost bit 63.'
            # Shrinking a dynamically rebuilt grid must reset its keyboard focus index.
            $grid.LogicalCount=16
            $null=$method.Invoke($grid,[System.Windows.Forms.KeyEventArgs[]]@((New-Object System.Windows.Forms.KeyEventArgs([System.Windows.Forms.Keys]::Space))))
            Assert-True ($grid.GetCpuChecked(15) -and $grid.Mask -eq 32768) 'Focus or mask was not clamped after topology change.'
            $grid.Mask=1
            $bitmap=New-Object System.Drawing.Bitmap($grid.Width,$grid.Height)
            try {
                $grid.DrawToBitmap($bitmap,(New-Object System.Drawing.Rectangle(0,0,$grid.Width,$grid.Height)))
                $selected=$grid.GetCpuBounds(0);$normal=$grid.GetCpuBounds(1)
                $a=$bitmap.GetPixel($selected.Left+20,$selected.Top+2)
                $b=$bitmap.GetPixel($normal.Left+20,$normal.Top+2)
                Assert-True ($a.ToArgb() -ne $b.ToArgb()) 'Selected CPU is visually indistinguishable.'
            } finally {$bitmap.Dispose()}
        } finally {$grid.Font.Dispose();$grid.Dispose()}
    }
    Test-Case 'user-mode PCI MSI/MSI-X probe handles non-existent device safely without RWEverything' {
        $info = [DeviceTweakerPciMsiNative]::QueryByPath('HKLM:\SYSTEM\CurrentControlSet\Enum\PCI\VEN_0000&DEV_0000\NONEXISTENT')
        Assert-True ($null -ne $info -and (-not $info.Known) -and (-not $info.Supported)) 'Invalid device must return Unknown capability without throwing.'
    }
    Test-Case 'DeviceTweakerMainSurface ApplyCardFilter filters categories and search queries cleanly' {
        $surface = New-Object DeviceTweakerMainSurface
        $b1 = New-Object System.Windows.Forms.Label; $b2 = New-Object System.Windows.Forms.Label
        try {
            $s1 = New-Object DeviceCardSlot
            $s1.CategoryBucket = 'GPU'; $s1.SearchText = 'nvidia rtx 4090 gpu'; $s1.CardHeight = 120; $s1.CurrentTop = 10; $s1.Visible = $true
            $s1.Controls.Add($b1); $s1.ControlBaseVisible.Add($true)
            $s2 = New-Object DeviceCardSlot
            $s2.CategoryBucket = 'USB'; $s2.SearchText = 'amd usb 4000hz mouse'; $s2.CardHeight = 120; $s2.CurrentTop = 140; $s2.Visible = $true
            $s2.Controls.Add($b2); $s2.ControlBaseVisible.Add($true)
            $surface.RegisterCardSlot($s1); $surface.RegisterCardSlot($s2)
            $null = $surface.ApplyCardFilter('USB', '', $null, 10, 10)
            Assert-True ($surface.GetVisibleCardCount() -eq 1 -and (-not $s1.Visible) -and $s2.Visible -and $s2.CurrentTop -eq 10) 'USB category filter failed.'
            $null = $surface.ApplyCardFilter('All', '4090', $null, 10, 10)
            Assert-True ($surface.GetVisibleCardCount() -eq 1 -and $s1.Visible -and (-not $s2.Visible)) 'Search query filter failed.'
            # Updating base visibility while filtered out must not bleed hidden control onto screen
            $s2.SetBaseVisible($b2, $false)
            Assert-True (-not $b2.Visible) 'Hidden slot control bled visible during active filter.'
            $null = $surface.ApplyCardFilter('All', '', $null, 10, 10)
            Assert-True ($surface.GetVisibleCardCount() -eq 2 -and $s1.Visible -and $s2.Visible -and $s2.CurrentTop -eq 140 -and (-not $b2.Visible)) 'Reset filter to All failed or lost SetBaseVisible state.'
        } finally { $b1.Dispose(); $b2.Dispose(); $surface.Dispose() }
    }
} else {
    Test-Case 'check mode rejects Linux before starting native UI or applying settings' {
        $engine=(Get-Process -Id $PID).Path
        $output=@(& $engine -NoLogo -NoProfile -File (Join-Path $folder 'Exovance-DeviceTweaker-v2.ps1') -Check 2>&1)
        Assert-True ($LASTEXITCODE -eq 2) 'Unsupported host must return 2.'
        Assert-True (($output -join "`n").Contains('Use Windows PowerShell 5.1 x64')) 'Missing host diagnostic.'
    }
}
Write-Host ('Exovance checks: {0} passed. No hardware settings were applied.' -f $script:Passed)
exit 0
