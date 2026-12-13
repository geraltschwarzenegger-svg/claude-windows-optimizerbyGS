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
                    $cool=0
                    $warm=0
                    for($y=4;$y -lt 12;$y++) { for($x=4;$x -lt 12;$x++) {
                        $pixel=$bitmap.GetPixel($x,$y)
                        if($pixel.A -le 128) { continue }
                        if($pixel.B -gt 143 -and $pixel.G -gt 100 -and $pixel.B -gt $pixel.R+15 -and $pixel.G -gt $pixel.R+15) { $cool++ }
                        if($pixel.R -gt 170 -and $pixel.R -gt $pixel.G+18 -and $pixel.G -gt $pixel.B+20) { $warm++ }
                    } }
                    Assert-True ($cool -ge 4 -and $warm -ge 2) 'The 16 px icon must show the cool chip mark and warm lightning accent.'
                    Assert-True ($bitmap.GetPixel(0,0).A -eq 0) 'The title-bar icon no longer has a transparent corner.'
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
    Test-Case 'ExovancePlatformInfo collects Desktop/Laptop and OS flags safely' {
        $plat = [ExovancePlatformInfo]::Collect()
        Assert-True ($null -ne $plat -and (-not [string]::IsNullOrWhiteSpace($plat.PlatformRoleLabel))) 'PlatformRoleLabel empty.'
        Assert-True ($plat.WindowsBuildNumber -gt 10000) 'WindowsBuildNumber invalid.'
    }
    Test-Case 'BuildPollingRateLookup skips bInterval=0 and detects multi-interface 8K keyboard' {
        $usbEnum = New-Object UsbEnumerationResult
        $epZero = New-Object UsbEndpointRecord
        $epZero.HostControllerIndex = 0; $epZero.HostControllerPath = 'PCI\VEN_8086&DEV_51ED\0'; $epZero.TopologyPath = 'HC0/RH/P1'; $epZero.PortNumber = 1
        $epZero.Speed = 'High'; $epZero.VendorId = '1234'; $epZero.ProductId = '5678'; $epZero.InterfaceNumber = 0; $epZero.AlternateSetting = 0
        $epZero.TransferType = 'Interrupt'; $epZero.Direction = 'IN'; $epZero.bInterval = 0
        $ep8k = New-Object UsbEndpointRecord
        $ep8k.HostControllerIndex = 0; $ep8k.HostControllerPath = 'PCI\VEN_8086&DEV_51ED\0'; $ep8k.TopologyPath = 'HC0/RH/P1'; $ep8k.PortNumber = 1
        $ep8k.Speed = 'High'; $ep8k.VendorId = '1234'; $ep8k.ProductId = '5678'; $ep8k.InterfaceNumber = 2; $ep8k.AlternateSetting = 0
        $ep8k.TransferType = 'Interrupt'; $ep8k.Direction = 'IN'; $ep8k.bInterval = 1
        $usbEnum.Endpoints.Add($epZero); $usbEnum.Endpoints.Add($ep8k)
        $lookup = [DeviceTweakerPathHelpers]::BuildPollingRateLookup($usbEnum)
        Assert-True ($lookup.ContainsKey('1234:5678') -and $lookup['1234:5678'].Hz -eq 8000.0 -and $lookup['1234:5678'].Tag -eq '8K') 'Multi-interface 8K polling detection failed when bInterval=0 present.'
    }
    Test-Case 'ExovanceUsbPortMapBuilder classifies Direct vs Hub, speed downgrade, audio sharing, and unused CPU port' {
        $snap = New-Object DeviceTopologySnapshot
        $usbEnum = New-Object UsbEnumerationResult
        $cap = New-Object UsbControllerCapabilityRecord
        $cap.HostControllerIndex = 0; $cap.HostControllerPath = '\\?\pci#ven_8086&dev_51ed&subsys_00000000&rev_01#3&11583659&0&a0#{3abf6f2d-71c4-462a-8a92-1e6861e6af27}'
        $cap.MaxSpeed = 'USB 3.2 Gen 1x1 (5 Gbps)'; $cap.PortSummary = 'P2:USB 3.2 Gen 1x1 (5 Gbps), P4:USB 3.2 Gen 1x1 (5 Gbps)'
        $usbEnum.ControllerCapabilities.Add($cap)
        $epMouse = New-Object UsbEndpointRecord
        $epMouse.HostControllerIndex = 0; $epMouse.HostControllerPath = $cap.HostControllerPath; $epMouse.TopologyPath = 'HC0/Port2/Port4'; $epMouse.PortNumber = 4
        $epMouse.Speed = 'High'; $epMouse.UsbVersion = '2.0'; $epMouse.VendorId = 'AAAA'; $epMouse.ProductId = '0001'; $epMouse.InterfaceNumber = 0; $epMouse.AlternateSetting = 0
        $epMouse.InterfaceClass = '0x03'; $epMouse.InterfaceProtocol = '0x02'; $epMouse.TransferType = 'Interrupt'; $epMouse.Direction = 'IN'; $epMouse.bInterval = 1
        $epMic = New-Object UsbEndpointRecord
        $epMic.HostControllerIndex = 0; $epMic.HostControllerPath = $cap.HostControllerPath; $epMic.TopologyPath = 'HC0/Port4'; $epMic.PortNumber = 4
        $epMic.Speed = 'High'; $epMic.UsbVersion = '3.0'; $epMic.VendorId = 'BBBB'; $epMic.ProductId = '0002'; $epMic.InterfaceNumber = 0; $epMic.AlternateSetting = 0
        $epMic.InterfaceClass = '0x01'; $epMic.TransferType = 'Isochronous'; $epMic.Direction = 'IN'; $epMic.bInterval = 1
        $epMsCtrl = New-Object UsbEndpointRecord
        $epMsCtrl.HostControllerIndex = 0; $epMsCtrl.HostControllerPath = $cap.HostControllerPath; $epMsCtrl.TopologyPath = 'HC0/Port3'; $epMsCtrl.PortNumber = 3
        $epMsCtrl.Speed = 'Full'; $epMsCtrl.UsbVersion = '2.0'; $epMsCtrl.VendorId = '045E'; $epMsCtrl.ProductId = '0B12'; $epMsCtrl.InterfaceNumber = 0; $epMsCtrl.AlternateSetting = 0
        $epMsCtrl.InterfaceClass = '0xFF'; $epMsCtrl.TransferType = 'Interrupt'; $epMsCtrl.Direction = 'IN'; $epMsCtrl.bInterval = 4
        $usbEnum.Endpoints.Add($epMouse); $usbEnum.Endpoints.Add($epMic); $usbEnum.Endpoints.Add($epMsCtrl)
        $snap.UsbEnumeration = $usbEnum
        $msNode = New-Object DeviceNode; $msNode.FriendlyName = 'Microsoft Xbox Wireless Controller'
        $snap.DevicesByInstanceId['USB\VID_045E&PID_0B12\1'] = $msNode
        $dm = New-Object DeviceDiscoveryModel
        $dm.TopologySnapshot = $snap
        $hids = [System.Collections.Generic.List[UsbHidDeviceInfo]]::new()
        $hm = New-Object UsbHidDeviceInfo; $hm.DeviceInstanceID = 'USB\VID_AAAA&PID_0001\1'; $hm.ProductString = 'MCHOSE L7 Ultra'; $hm.DeviceType = 'Mouse'
        $hids.Add($hm)
        $auds = [System.Collections.Generic.List[AudioEndpointInfo]]::new()
        $am = New-Object AudioEndpointInfo; $am.UsbVidPid = 'BBBB:0002'; $am.AudioDevice = 'HyperX SoloCast'; $am.AudioType = 'Microphone'
        $auds.Add($am)
        $map = [ExovanceUsbPortMapBuilder]::Build($dm, $hids, $auds, $null, $false, $true)
        Assert-True ($map.Count -eq 3) "Expected 3 USB map rows, got $($map.Count)."
        $mRow = @($map | Where-Object { $_.Role -eq 'Mouse' })[0]
        $aRow = @($map | Where-Object { $_.Role -eq 'Microphone' })[0]
        $cRow = @($map | Where-Object { $_.VidPid -eq '045E:0B12' })[0]
        Assert-True ($null -ne $mRow -and $mRow.IsViaHub -and $mRow.PortPathDisplay -eq 'Port #2 -> Hub -> Port #4' -and $mRow.DescriptorPollingHz -eq 8000.0 -and $mRow.SharesControllerWithAudioOrCam -and $mRow.StatusLevel -eq 'CRITICAL' -and $mRow.SpeedGroupOrder -eq 2) 'Mouse hub/8K/shared-audio classification failed.'
        Assert-True ($null -ne $aRow -and (-not $aRow.IsViaHub) -and $aRow.PortPathDisplay -eq 'Port #4 (Direct)' -and $aRow.HasSpeedDowngrade -and $aRow.StatusLevel -eq 'WARN') 'USB 3.0 speed downgrade detection failed.'
        Assert-True ($null -ne $cRow -and $cRow.Role -eq 'Controller' -and $cRow.SpeedGroupOrder -eq 3) "Microsoft Xbox Controller misclassified as $($cRow.Role)."
        $insp = New-Object ExovanceUsbInspectorForm($map, 'Desktop', '')
        try {
            Assert-True ($insp.Text -like '*USB Ports*') 'USB Inspector form title missing.'
        } finally { $insp.Dispose() }
    }
    Test-Case 'ExovanceRawInputPollingForm constructs and disposes cleanly with zero GDI leaks' {
        $rf = New-Object ExovanceRawInputPollingForm(8000.0, 'MCHOSE L7 Ultra', 1000.0, 'Wooting 60HE')
        try {
            Assert-True ($rf.Text -like '*Polling Rate*') 'Polling form title missing.'
        } finally { $rf.Dispose() }
    }
    Test-Case 'Live CM_RESOURCE_LIST parser distinguishes MSI/MSI-X vs Line INTx and rejects truncated buffers' {
        # Build synthetic CM_RESOURCE_LIST: 1 full descriptor, 1 partial interrupt descriptor (Type=2)
        $msgBuf = [byte[]]::new(4 + 16 + 20)
        $msgBuf[0] = 1 # FullCount = 1
        $msgBuf[4 + 12] = 1 # PartialCount = 1
        $msgBuf[20 + 0] = 2 # CmResourceTypeInterrupt
        $msgBuf[20 + 2] = 2 # CM_RESOURCE_INTERRUPT_MESSAGE (0x02)
        $anyMsg = $false; $anyLine = $false; $cnt = 0
        $okMsg = [DeviceTweakerPciMsiNative]::TryParseCmResourceListInterrupts($msgBuf, [ref]$anyMsg, [ref]$anyLine, [ref]$cnt)
        Assert-True ($okMsg -and $anyMsg -and (-not $anyLine) -and $cnt -eq 1) 'MSI/MSI-X CM_RESOURCE_LIST parsing failed.'
        $lineBuf = [byte[]]$msgBuf.Clone()
        $lineBuf[20 + 2] = 0 # Level-triggered Line INTx
        $okLine = [DeviceTweakerPciMsiNative]::TryParseCmResourceListInterrupts($lineBuf, [ref]$anyMsg, [ref]$anyLine, [ref]$cnt)
        Assert-True ($okLine -and (-not $anyMsg) -and $anyLine -and $cnt -eq 1) 'Line INTx CM_RESOURCE_LIST parsing failed.'
        $badBuf = [byte[]]@(1,0,0,0, 0,0,0,0)
        $okBad = [DeviceTweakerPciMsiNative]::TryParseCmResourceListInterrupts($badBuf, [ref]$anyMsg, [ref]$anyLine, [ref]$cnt)
        Assert-True (-not $okBad) 'Truncated CM_RESOURCE_LIST must fail safely.'
    }
    Test-Case 'ReservedCpuSets byte builder enforces 8-byte alignment and short masks decode cleanly' {
        $b16 = [ReservedCpuSetsUiNative]::BuildReservedCpuSetsBytesFromCores(@(12,13), 16)
        Assert-True ($b16.Length -eq 8 -and ($b16.Length % 8) -eq 0) "Expected 8-byte aligned ReservedCpuSets, got $($b16.Length)."
        $b72 = [ReservedCpuSetsUiNative]::BuildReservedCpuSetsBytesFromCores(@(64), 72)
        Assert-True ($b72.Length -eq 16 -and ($b72.Length % 8) -eq 0) "Expected 16-byte aligned ReservedCpuSets for >64 CPUs, got $($b72.Length)."
    }
    Test-Case 'ExovanceToggleSwitch renders cleanly and ExovanceMouseThrottleNative / ExovanceDevicePowerNative work read-only' {
        $sw = New-Object ExovanceToggleSwitch
        $bmp = New-Object System.Drawing.Bitmap(140, 30)
        try {
            $sw.SetBounds(0, 0, 140, 30)
            $sw.Checked = $false; $sw.DrawToBitmap($bmp, (New-Object System.Drawing.Rectangle(0,0,140,30)))
            $sw.Checked = $true; $sw.DrawToBitmap($bmp, (New-Object System.Drawing.Rectangle(0,0,140,30)))
            $sw.Enabled = $false; $sw.DrawToBitmap($bmp, (New-Object System.Drawing.Rectangle(0,0,140,30)))
        } finally { $bmp.Dispose(); $sw.Dispose() }
        Assert-True ([ExovanceMouseThrottleNative]::DurationFromPresetIndex(0) -eq 20 -and [ExovanceMouseThrottleNative]::LabelFromDuration(20) -eq '50Hz') 'MouseThrottle 50Hz preset mismatch.'
        Assert-True ([ExovanceMouseThrottleNative]::DurationFromPresetIndex(2) -eq 8 -and [ExovanceMouseThrottleNative]::LabelFromDuration(8) -eq '125Hz') 'MouseThrottle 125Hz preset mismatch.'
        $mtSt = [ExovanceMouseThrottleNative]::ReadState()
        Assert-True ($null -ne $mtSt -and (-not [string]::IsNullOrWhiteSpace($mtSt.StatusText))) 'MouseThrottle ReadState returned empty status.'
        $pwrOut = $false
        $exposed = [ExovanceDevicePowerNative]::TryGetPowerSaving('PCI\VEN_0000&DEV_0000\NONEXISTENT', [ref]$pwrOut)
        Assert-True (-not $exposed) 'Non-existent PCI path must return PowerSavingExposed=false.'
        $mMatch = [ExovanceDevicePowerNative].GetMethod('MatchesWmiInstance', [System.Reflection.BindingFlags]'NonPublic,Static')
        Assert-True ($null -ne $mMatch) 'ExovanceDevicePowerNative.MatchesWmiInstance missing.'
        Assert-True ([bool]$mMatch.Invoke($null, @('PCI\VEN_8086&DEV_51ED\3&11583659&0&A0_0', 'PCI\VEN_8086&DEV_51ED\3&11583659&0&A0'))) 'Exact + _0 suffix must match.'
        Assert-True (-not [bool]$mMatch.Invoke($null, @('PCI\VEN_8086&DEV_51ED\3&11583659&0&A0_0', 'PCI\VEN_8086&DEV_51ED\3&11583659&0&A'))) 'Prefix collision A vs A0_0 must NOT match.'
        Assert-True (-not [bool]$mMatch.Invoke($null, @('PCI\VEN_8086&DEV_51ED\3&11583659&0&10_0', 'PCI\VEN_8086&DEV_51ED\3&11583659&0&1'))) 'Prefix collision 1 vs 10_0 must NOT match.'
    }
    Test-Case 'ReflowMsiPanelToRight moves all v2.4 PowerSaving and MouseThrottle controls in lockstep' {
        $gb = [DeviceEditorControl]::new()
        $gb.Width = 1000
        $panelEl = $gb.AddBorderElement(500, 30, 420, 310, [ExovancePalette]::SurfaceAlt, [ExovancePalette]::Border)
        $sep = [System.Windows.Forms.Panel]::new(); $sep.Left = 512
        $pwrT = [ExovanceToggleSwitch]::new(); $pwrT.Left = 670
        $mtT = [ExovanceToggleSwitch]::new(); $mtT.Left = 670
        $mtC = [System.Windows.Forms.ComboBox]::new(); $mtC.Left = 778
        $mtL = [System.Windows.Forms.Label]::new(); $mtL.Left = 514
        $st = [DeviceEditorState]::new()
        $st.GroupBox = $gb; $st.MsiPanel = $panelEl
        $st.PowerSavingSeparator = $sep; $st.PowerSavingToggle = $pwrT
        $st.MouseThrottleToggle = $mtT; $st.MouseThrottleCombo = $mtC; $st.MouseThrottleStatusLabel = $mtL
        try {
            $tSup = [DeviceEditorState].Assembly.GetType('DeviceEditorNativeUiSupport')
            Assert-True ($null -ne $tSup) 'Internal type DeviceEditorNativeUiSupport not found in compiled assembly.'
            $mReflow = $tSup.GetMethod('ReflowMsiPanelToRight', [System.Reflection.BindingFlags]'Public,NonPublic,Static')
            Assert-True ($null -ne $mReflow) 'ReflowMsiPanelToRight method missing.'
            [void]$mReflow.Invoke($null, @($st, 5))
            $dx = $panelEl.Left - 500
            Assert-True ($dx -eq 75) "Expected dx=75 (1000-420-5-500), got $dx"
            Assert-True ($sep.Left -eq (512 + $dx)) 'PowerSavingSeparator did not move with msiPanel.'
            Assert-True ($pwrT.Left -eq (670 + $dx)) 'PowerSavingToggle did not move with msiPanel.'
            Assert-True ($mtT.Left -eq (670 + $dx)) 'MouseThrottleToggle did not move with msiPanel.'
            Assert-True ($mtC.Left -eq (778 + $dx)) 'MouseThrottleCombo did not move with msiPanel.'
            Assert-True ($mtL.Left -eq (514 + $dx)) 'MouseThrottleStatusLabel did not move with msiPanel.'
        } finally {
            $sep.Dispose(); $pwrT.Dispose(); $mtT.Dispose(); $mtC.Dispose(); $mtL.Dispose(); $gb.Dispose()
        }
    }
} else {
    Test-Case 'check mode rejects Linux before starting native UI or applying settings' {
        $engine=(Get-Process -Id $PID).Path
        $output=@(& $engine -NoLogo -NoProfile -File (Join-Path $folder 'Exovance-DeviceTweaker-v2.ps1') -Check 2>&1)
        Assert-True ($LASTEXITCODE -eq 2) 'Unsupported host must return 2.'
        Assert-True (($output -join "`n").Contains('Use Windows PowerShell 5.1 x64')) 'Missing host diagnostic.'
    }
}
Test-Case 'Get-ExovanceAutoAuditReport is read-only and detects Core 0, E-core 8K mouse, Hub, X3D Balanced, and Laptop Idle bugs' {
    $auditFn = @($app.FindAll({ param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Get-ExovanceAutoAuditReport' }, $true))
    Assert-True ($auditFn.Count -eq 1) 'Get-ExovanceAutoAuditReport function missing.'
    foreach ($fnName in @('Get-ExovanceAutoAuditReport','Show-ExovanceAutoAuditDialog','Show-ExovanceUsbMapDialog','Show-ExovancePollingTestDialog')) {
        $fnNodes = @($app.FindAll({ param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $fnName }, $true))
        Assert-True ($fnNodes.Count -eq 1) "Missing function: $fnName"
        Assert-True ($fnNodes[0].Extent.Text -notmatch 'Set-Device|SetValue|New-ItemProperty|Remove-ItemProperty') "$fnName must remain 100% read-only."
    }
    . ([scriptblock]::Create($auditFn[0].Extent.Text))
    $devs = @(
        [pscustomobject]@{ Category = 'GPU'; Role = 'GPU'; DisplayName = 'NVIDIA GeForce RTX 4080' },
        [pscustomobject]@{ Category = 'USB'; Roles = @('Mouse'); DisplayName = 'Chipset USB | Roles: Mouse 8K'; MaxPollingHz = 8000 },
        [pscustomobject]@{ Category = 'Audio'; Role = 'Audio'; DisplayName = 'Realtek Audio' }
    )
    $health = [pscustomobject]@{
        CoreMap        = @{ 0 = @('Realtek Audio'); 12 = @('Chipset USB | Roles: Mouse 8K', 'Realtek Audio') }
        Core0Devices   = @('Realtek Audio')
        CollisionCores = @(12)
        MsiOffCapable  = @('NVIDIA GeForce RTX 4080')
        PinnedDevices  = 2
        TotalDevices   = 3
    }
    $usbMap = @(
        [pscustomobject]@{ DeviceName = 'MCHOSE L7 Ultra'; Role = 'Mouse'; DescriptorPollingHz = 8000; DescriptorPollingLabel = '8K (125 us)'; IsViaHub = $true; PortPathDisplay = 'Port #2 -> Hub -> Port #4'; HasSpeedDowngrade = $false; SharesControllerWithAudioOrCam = $true; ControllerOrigin = 'Chipset'; UsbVersion = '2.0'; DeviceLinkSpeed = 'USB 2.0 High-Speed (480 Mbps)' }
    )
    $platLaptop = [pscustomobject]@{
        IsLaptop = $true; PlatformRoleLabel = 'Laptop'; ActivePowerSchemeName = 'Ultimate Performance'; IsBalancedPowerPlan = $false
        UsbSelectiveSuspendAc = 1; ProcessorIdleDisableAc = 1; WindowsProductName = 'Windows 11 Pro'; WindowsDisplayVersion = '24H2'
        WindowsBuildNumber = 26100; WindowsUbr = 1; HagsEnabled = $true; GameModeEnabled = $false; WindowedOptEnabled = $true; VbsEnabled = $true
    }
    $rep = Get-ExovanceAutoAuditReport -Devices $devs -HealthSnapshot $health -UsbPortMap $usbMap -PlatformSnapshot $platLaptop -LogicalCount 16 -PhysicalCount 10 -IsHetero $true -IsDualCcd $true -Ccd0L3Bytes 96MB -Ccd1L3Bytes 32MB -PCoreIndices @(0..11)
    Assert-True ($rep.CriticalCount -ge 4) "Expected >=4 critical findings (Core0, E-core 8K, Hub 8K, X3D Balanced/GameMode, Laptop IdleDisable), got $($rep.CriticalCount)."
    Assert-True ($rep.RecommendedCores.Count -eq 3) 'Expected 3 recommended core rows.'
    foreach ($rc in $rep.RecommendedCores) {
        Assert-True ($rc.RecommendedCores -notmatch '\bCPU 0\b') "Auto Audit recommended Core 0 for $($rc.Device)!"
    }
    $mouseRec = @($rep.RecommendedCores | Where-Object { $_.Device -like '*Mouse 8K*' })[0]
    Assert-True ($mouseRec.RecommendedCores -like '*P-core*' -or $mouseRec.RecommendedCores -like '*CCD*') 'Auto Audit did not recommend dedicated P-core/CCD core for 8K mouse.'
    # Dual-CCD X3D: 32T (CCD0=0..15 96MB V-Cache, CCD1=16..31 32MB) must keep GPU & Mouse on CCD1 (>=16) and distinct physical cores
    $repX3d = Get-ExovanceAutoAuditReport -Devices $devs -HealthSnapshot $health -UsbPortMap $usbMap -PlatformSnapshot $platLaptop -LogicalCount 32 -PhysicalCount 16 -IsHetero $false -IsDualCcd $true -Ccd0L3Bytes 96MB -Ccd1L3Bytes 32MB -PCoreIndices @(0..31)
    $gpuX3d = @($repX3d.RecommendedCores | Where-Object { $_.Device -like '*RTX 4080*' })[0]
    Assert-True ($gpuX3d.RecommendedCores -match 'CPU (1[6-9]|2\d|3\d), (1[6-9]|2\d|3\d)') "Dual-CCD X3D GPU recommendation leaked onto V-Cache CCD0 or paired SMT siblings: $($gpuX3d.RecommendedCores)"
    # Single-core CPU safety: must never recommend non-existent CPU 1
    $rep1c = Get-ExovanceAutoAuditReport -Devices $devs -HealthSnapshot $health -UsbPortMap @() -PlatformSnapshot $platLaptop -LogicalCount 1 -PhysicalCount 1 -IsHetero $false -IsDualCcd $false -PCoreIndices @(0)
    foreach ($rc1 in $rep1c.RecommendedCores) {
        Assert-True ($rc1.RecommendedCores -eq 'Auto (Windows)') "Single-core CPU must recommend Auto (Windows), got $($rc1.RecommendedCores)"
    }
}
Test-Case 'Hybrid Intel E-core offload never unrolls ArrayList via if-assignment before Remove()' {
    Assert-True (-not $source.Contains('$pool = if ($ringEPool.Count -gt 0)')) 'Pipeline-unrolled ArrayList bug reappeared in Auto Optimization!'
    Assert-True ($source.Contains('[void]$ringEPool.Remove([int]$ecore)') -and $source.Contains('[void]$lpEPool.Remove([int]$ecore)')) 'Direct RingE/LpE ArrayList.Remove() calls missing.'
    $ringTest = [System.Collections.ArrayList]::new()
    [void]$ringTest.Add(12); [void]$ringTest.Add(13)
    $lpTest = [System.Collections.ArrayList]::new()
    [void]$lpTest.Add(14)
    $picked = @()
    foreach ($n in 1..4) {
        if ($ringTest.Count -gt 0) { $e = [int]$ringTest[0]; [void]$ringTest.Remove($e); $picked += $e }
        elseif ($lpTest.Count -gt 0) { $e = [int]$lpTest[0]; [void]$lpTest.Remove($e); $picked += $e }
        else { break }
    }
    Assert-True (($picked -join ',') -eq '12,13,14') "Hybrid E-core pool drain mismatch: $($picked -join ',')"
}
Test-Case 'Reset to Windows defaults uses valid Remove-DeviceTweakerRegistryValue and dual-GPU separates secondary iGPU' {
    Assert-True (-not $source.Contains('Remove-ExovanceRegistryValue')) 'Non-existent Remove-ExovanceRegistryValue call remains in script!'
    foreach ($fnName in @('Test-ExovanceIntegratedGpu','Test-ExovanceSecondaryIntegratedGpu','Get-ExovanceRecommendedPriority')) {
        $fnAst = $app.Find({ param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $fnName }, $true)
        Assert-True ($null -ne $fnAst) "Missing function $fnName"
        . ([scriptblock]::Create($fnAst.Extent.Text))
    }
    $rtx  = [pscustomobject]@{ Category = 'PCI'; Role = 'GPU'; DisplayName = 'GPU - NVIDIA GeForce RTX 4050 Laptop GPU' }
    $igpu = [pscustomobject]@{ Category = 'PCI'; Role = 'GPU'; DisplayName = 'GPU - Intel(R) UHD Graphics' }
    Assert-True (-not (Test-ExovanceSecondaryIntegratedGpu -Device $rtx -AllGpus @($rtx, $igpu))) 'Discrete RTX wrongly classified as secondary iGPU.'
    Assert-True (Test-ExovanceSecondaryIntegratedGpu -Device $igpu -AllGpus @($rtx, $igpu)) 'Intel UHD alongside RTX must be classified as secondary iGPU.'
    Assert-True (-not (Test-ExovanceSecondaryIntegratedGpu -Device $igpu -AllGpus @($igpu))) 'Sole iGPU on single-GPU system must stay primary.'
    Assert-True ((Get-ExovanceRecommendedPriority -Device $rtx -AllGpus @($rtx, $igpu)) -eq 3) 'Discrete GPU priority should be High (3).'
    Assert-True ((Get-ExovanceRecommendedPriority -Device $igpu -AllGpus @($rtx, $igpu)) -eq 2) 'Secondary iGPU priority should be Normal (2).'
}
Write-Host ('Exovance checks: {0} passed. No hardware settings were applied.' -f $script:Passed)
exit 0
