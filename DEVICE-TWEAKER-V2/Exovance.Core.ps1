# Exovance Device Tweaker v2: testable affinity, RSS and registry support.
# Loading this file defines functions only; it never applies settings.
function Test-ExovanceNetworkWritable {
    param($Device)
    if ($null -eq $Device -or $Device.Category -ne 'Network') { return $false }
    # Names and the NDIS/NetAdapterCx driver model do not establish physicality.
    # IRQ/MSI editing currently supports physical PCI/PCIe adapters only.
    foreach ($flag in @('Virtual','SoftwareInterface')) {
        if ($Device.$flag -eq $true) { return $false }
    }
    foreach ($flag in @('HardwareInterface','PhysicalAdapter')) {
        if ($null -ne $Device.$flag -and $Device.$flag -eq $false) { return $false }
    }
    $physical = $false
    foreach ($field in @('PNPID','ConfigPath','RegistryPath')) {
        $path = [string]$Device.$field
        if ($path -match '(?i)(?:^|\\Enum\\)(?:SWD|ROOT|VMBUS|USB|BTH)\\') { return $false }
        if ($path -match '(?i)(?:^|\\Enum\\)PCI\\VEN_[0-9A-F]{4}&DEV_[0-9A-F]{4}(?:&|\\|$)') { $physical = $true }
    }
    if ($Device.ConfigPath -and $Device.ConfigPath -notmatch '\\Enum\\PCI\\VEN_[0-9A-F]{4}&DEV_[0-9A-F]{4}[^\\]*\\[^\\]+$') { return $false }
    return $physical
}

function Get-ExovanceWritableDevices {
    param([System.Collections.IEnumerable]$Devices)
    foreach ($device in $Devices) {
        if ($null -eq $device) { continue }
        if ($device.Category -ne 'Network' -or (Test-ExovanceNetworkWritable $device)) { $device }
        else {
            Write-Host ('[Exovance] Read only: {0} (virtual, non-PCI or unverified network adapter; no IRQ/MSI/RSS writes).' -f $device.DisplayName) -ForegroundColor DarkYellow
            Write-ExovanceLogEvent -Code NetworkWriteSkipped -Stage Plan -DevicePath ([string]$device.ConfigPath) -Message ([string]$device.DisplayName+': запись пропущена — адаптер только для просмотра')
        }
    }
}

# Only explicit, supported adapter/mode pairs enter either automatic plan.
function Get-ExovanceAutoNetworkMode {
    param($Device, [string]$Mode = 'KEEP')
    if (-not (Test-ExovanceNetworkWritable $Device)) { return 'KEEP' }
    if ($Device.Role -eq 'NDIS' -and $Mode -in @('RSS','IRQ','BOTH')) { return $Mode }
    if ($Device.Role -eq 'NetAdapterCx' -and $Mode -in @('IRQ','BOTH')) { return 'IRQ' }
    return 'KEEP'
}

function Get-ExovanceAutoPlanDevices {
    param([System.Collections.IEnumerable]$Devices, [string]$Mode = 'KEEP')
    foreach ($device in $Devices) {
        if ($null -eq $device) { continue }
        if ($device.Category -ne 'Network' -or (Get-ExovanceAutoNetworkMode $device $Mode) -ne 'KEEP') {
            $device
        } else {
            Write-ExovanceLogEvent -Code NetworkKept -Stage Plan -DevicePath ([string]$device.ConfigPath) -Message ("$($device.DisplayName) — сетевые настройки сохранены без изменений ($Mode)")
        }
    }
}

function Resolve-ExovanceNdisMode {
    param([string]$DialogResult, [string]$SelectedMode)
    if ($DialogResult -eq 'OK' -and @('KEEP','RSS','IRQ','BOTH') -contains $SelectedMode) { return $SelectedMode.ToUpperInvariant() }
    return $null
}

function ConvertTo-ExovanceAffinityMask {
    param([int[]]$Processors)
    [uint64]$mask = 0
    foreach ($processor in $Processors) {
        if ($processor -lt 0 -or $processor -ge 64) { throw 'Processor index must be in group 0, range 0..63.' }
        $mask = $mask -bor ([uint64]1 -shl $processor)
    }
    return $mask
}

function Assert-ExovanceAffinityMask {
    param([uint64]$Mask, [int]$LogicalCount)
    if ($LogicalCount -lt 1 -or $LogicalCount -gt 64) { throw 'Cannot validate affinity against the active CPU topology.' }
    [uint64]$allowed = [uint64]::MaxValue -shr (64 - $LogicalCount)
    if (($Mask -band $allowed) -ne $Mask) { throw 'Affinity mask contains processors outside the active topology.' }
}

function Get-ExovanceProcessorGroupCount {
    if (-not ('ExovancePlatform' -as [type])) {
        Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class ExovancePlatform {
    [DllImport("kernel32.dll")] public static extern ushort GetActiveProcessorGroupCount();
}
'@ -ErrorAction Stop
    }
    return [int][ExovancePlatform]::GetActiveProcessorGroupCount()
}

function Assert-ExovanceProcessorGroups {
    param([int]$GroupCount)
    if ($GroupCount -ne 1) { throw 'Multiple processor groups are not supported by this version. No settings were changed.' }
}

function Assert-ExovanceHost {
    param([switch]$RequireAdministrator)
    if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT -or
        $PSVersionTable.PSEdition -ne 'Desktop' -or $PSVersionTable.PSVersion -lt [version]'5.1' -or
        -not [Environment]::Is64BitProcess) { throw 'Use Windows PowerShell 5.1 x64 on Windows. No settings were changed.' }
    Assert-ExovanceProcessorGroups -GroupCount (Get-ExovanceProcessorGroupCount)
    if ($RequireAdministrator) {
        $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
        $principal = New-Object Security.Principal.WindowsPrincipal($identity)
        if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw 'Run Exovance Device Tweaker v2 as Administrator.' }
    }
}

function Reset-ExovanceWriteFailures {
    $script:ExovanceWriteFailures = [System.Collections.Generic.List[string]]::new()
}
function Add-ExovanceWriteFailure {
    param([string]$Message, [string]$DevicePath='', [string]$Setting='', [string]$ErrorCode='', [string]$ExceptionType='')
    if ($null -eq $script:ExovanceWriteFailures) { Reset-ExovanceWriteFailures }
    $script:ExovanceWriteFailures.Add($Message)
    $data = [ordered]@{Setting=$Setting}
    if (-not [string]::IsNullOrWhiteSpace($ErrorCode)) { $data['ErrorCode'] = $ErrorCode }
    if (-not [string]::IsNullOrWhiteSpace($ExceptionType)) { $data['ExceptionType'] = $ExceptionType }
    Write-ExovanceLogEvent -Level Error -Code WriteFailure -Stage Write -DevicePath $DevicePath -Message $Message -Data $data
    Set-ExovanceUiFeedback -State Error -Text 'Action incomplete - review error details'
    Write-Warning $Message
}
function Assert-ExovanceWritesSucceeded {
    if ($null -ne $script:ExovanceWriteFailures -and $script:ExovanceWriteFailures.Count -gt 0) {
        throw ('One or more settings failed. Already applied changes were not rolled back. ' + ($script:ExovanceWriteFailures -join '; '))
    }
}

function Get-ExovanceRegistryState {
    param([string]$RegistryPath, [string]$Name)
    $relative = Get-RelativeRegistryPath $RegistryPath
    if ([string]::IsNullOrWhiteSpace($relative)) { throw 'Invalid registry path.' }
    $key = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($relative, $false)
    try {
        if ($null -eq $key -or $key.GetValueNames() -notcontains $Name) {
            return [pscustomobject]@{Name=$Name; Present=$false; Kind=$null; Value=$null}
        }
        return [pscustomobject]@{
            Name=$Name; Present=$true; Kind=$key.GetValueKind($Name).ToString()
            Value=$key.GetValue($Name, $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        }
    } finally { if ($null -ne $key) { $key.Dispose() } }
}

function Set-ExovanceRegistryState {
    param([string]$RegistryPath, [Parameter(Mandatory=$true)]$State, [switch]$ReturnOriginal)
    # Capture the previous value only when a caller needs rollback.
    if ($ReturnOriginal) { $previous = Get-ExovanceRegistryState $RegistryPath $State.Name }
    $relative = Get-RelativeRegistryPath $RegistryPath
    if ([string]::IsNullOrWhiteSpace($relative)) { throw 'Invalid registry path.' }
    # Deleting an absent value must not create a registry key.
    $key = if ($State.Present) { [Microsoft.Win32.Registry]::LocalMachine.CreateSubKey($relative) }
           else { [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($relative, $true) }
    try {
        if ($null -eq $key) {
            if ($State.Present) { throw ('Cannot open registry key: ' + $RegistryPath) }
            if ($ReturnOriginal) { return $previous }
            return
        }
        if (-not $State.Present) {
            $key.DeleteValue([string]$State.Name, $false)
            if ($ReturnOriginal) { return $previous }
            return
        }
        $kind = [Microsoft.Win32.RegistryValueKind][Enum]::Parse([Microsoft.Win32.RegistryValueKind], [string]$State.Kind, $true)
        $value = $State.Value
        switch ($kind) {
            DWord { $value = [int]$value }
            QWord { $value = [long]$value }
            Binary { $value = [byte[]]$value }
            MultiString { $value = [string[]]$value }
            default { $value = [string]$value }
        }
        $key.SetValue([string]$State.Name, $value, $kind)
        if ($ReturnOriginal) { return $previous }
    } finally { if ($null -ne $key) { $key.Dispose() } }
}

function Set-ExovanceRegistryValue {
    param([string]$RegistryPath, [string]$Name, $Value, [string]$Kind='String')
    Set-ExovanceRegistryState -RegistryPath $RegistryPath -State ([pscustomobject]@{Name=$Name; Present=$true; Kind=$Kind; Value=$Value})
}

function Get-ExovanceRssKeywords {
    return @('*RssBaseProcNumber','*NumRssQueues','*RssBaseProcGroup','*RssMaxProcNumber','*RssMaxProcGroup','*MaxRssProcessors','*NumaNodeId')
}
function Get-ExovanceRssSnapshot {
    param([string]$RegistryPath)
    foreach ($name in (Get-ExovanceRssKeywords)) { Get-ExovanceRegistryState -RegistryPath $RegistryPath -Name $name }
}
function Assert-ExovanceRssSnapshot {
    param([string]$RegistryPath, [object[]]$Snapshot)
    $expected = @(Get-ExovanceRssKeywords)
    $names = @($Snapshot | ForEach-Object { [string]$_.Name })
    if ($names.Count -ne $expected.Count -or @($expected | Where-Object { $names -notcontains $_ }).Count -ne 0) { throw 'Incomplete RSS snapshot; nothing was restored.' }
    # Validate all entries before writing any value from an imported backup.
    foreach ($state in $Snapshot) {
        if ($expected -notcontains [string]$state.Name -or $state.Present -isnot [bool]) { throw 'Invalid RSS snapshot entry.' }
        if ($state.Name -isnot [string]) { throw 'Invalid RSS name.' }
        if ($state.Present -and $state.Kind -isnot [string]) { throw 'Invalid RSS registry type.' }
        if ($state.Present -and @('String','DWord') -notcontains [string]$state.Kind) { throw 'Unsupported RSS snapshot registry type.' }
        if ($state.Present) {
            if ($null -eq $state.Value) { throw 'Missing RSS snapshot value.' }
            if ($state.Kind -eq 'String' -and $state.Value -isnot [string]) { throw 'Invalid RSS string.' }
            if ($state.Kind -eq 'DWord') {
                if ($state.Value -isnot [int] -and $state.Value -isnot [long]) { throw 'Invalid RSS DWORD.' }
                $null = [int]$state.Value
            }
        }
    }
}

function Restore-ExovanceRssSnapshot {
    param([string]$RegistryPath, [object[]]$Snapshot, [Collections.Generic.List[object]]$Plan)
    Assert-ExovanceRssSnapshot -RegistryPath $RegistryPath -Snapshot $Snapshot
    if ($null -ne $Plan) {
        foreach ($state in $Snapshot) { $Plan.Add([pscustomobject]@{Path=$RegistryPath;State=$state}) }
        return
    }
    try {
        Set-ExovanceRegistryGroup -Path $RegistryPath -Changes $Snapshot
    } catch { Add-ExovanceWriteFailure ('RSS restore: ' + $_.Exception.Message); throw }
}

function Get-ExovanceRssPlan {
    param([int]$BaseProcessor, [int]$QueueCount, [int]$LogicalCount, [hashtable]$PhysicalCoreMap=@{})
    if ($LogicalCount -lt 1 -or $LogicalCount -gt 64 -or $BaseProcessor -lt 0 -or $BaseProcessor -ge $LogicalCount) { throw 'RSS processor is outside the supported group 0 topology.' }
    if ($QueueCount -lt 1) { throw 'RSS queue count must be positive.' }
    $processors = [System.Collections.Generic.List[int]]::new()
    $physical = @{}
    for ($cpu = $BaseProcessor; $cpu -lt $LogicalCount; $cpu++) {
        $unit = if ($PhysicalCoreMap.ContainsKey($cpu)) { [int]$PhysicalCoreMap[$cpu] } else { $cpu }
        if (-not $physical.ContainsKey($unit)) {
            $processors.Add($cpu); $physical[$unit]=$true
            if ($processors.Count -eq $QueueCount) { break }
        }
    }
    if ($processors.Count -lt $QueueCount) { throw 'Not enough physical cores at or above the selected RSS base. Reduce queues or choose an earlier base.' }
    return [pscustomobject]@{BaseProcessor=$BaseProcessor; MaxProcessor=$processors[$processors.Count-1]; Processors=$processors.ToArray(); QueueCount=$QueueCount}
}

function Set-ExovanceRssConfiguration {
    param([string]$RegistryPath, [int]$BaseProcessor, [int]$QueueCount=1)
    try {
        $plan = Get-ExovanceRssPlan -BaseProcessor $BaseProcessor -QueueCount $QueueCount -LogicalCount $script:cachedLogicalCount -PhysicalCoreMap $script:PhysicalCoreIdByLogicalProcessor
        # Preserve driver NUMA preferences instead of forcing NUMA node zero.
        Assert-ExovanceRssProfile $RegistryPath
        $before = @(Get-ExovanceRssSnapshot $RegistryPath)
        $values = [ordered]@{
            '*RssBaseProcNumber'=[string]$plan.BaseProcessor; '*NumRssQueues'=[string]$plan.QueueCount
            '*RssBaseProcGroup'='0'; '*RssMaxProcGroup'='0'
            '*MaxRssProcessors'=[string]$plan.Processors.Count; '*RssMaxProcNumber'=[string]$plan.MaxProcessor
        }
        try {
            foreach ($name in $values.Keys) { Set-ExovanceRegistryValue -RegistryPath $RegistryPath -Name $name -Value $values[$name] }
        } catch {
            $cause = $_.Exception.Message
            $rbErr = ''
            try { Restore-ExovanceRssSnapshot -RegistryPath $RegistryPath -Snapshot $before } catch { $rbErr = '; rollback failed: ' + $_.Exception.Message }
            throw ('RSS configuration failed: ' + $cause + $rbErr)
        }
        Write-ExovanceSettingAccepted -DevicePath $RegistryPath -Setting 'RSS' -Value ('base='+$plan.BaseProcessor+'; max='+$plan.MaxProcessor+'; queues='+$plan.QueueCount)
        return $plan
    } catch { Add-ExovanceWriteFailure -DevicePath $RegistryPath -Setting 'RSS' -ErrorCode ('0x' + $_.Exception.HResult.ToString('X8')) -ExceptionType $_.Exception.GetType().Name ('RSS: ' + $_.Exception.Message); throw }
}

function Set-ExovanceUiFeedback {
    param([ValidateSet('Ready','Changed','Working','Applied','Error')][string]$State, [string]$Text)
    if ($State -eq 'Applied' -and $null -ne $script:ExovanceWriteFailures -and $script:ExovanceWriteFailures.Count -gt 0) {
        $State = 'Error'; $Text = 'Action incomplete - review error details'
    }
    $script:ExovanceUiState = $State
    $script:ExovanceUiMessage = $Text
    if ($null -ne $script:ExovanceFeedbackItem) {
        $color = switch ($State) {
            'Changed' { [System.Drawing.Color]::FromArgb(251,191,36) }
            'Working' { [System.Drawing.Color]::FromArgb(167,139,250) }
            'Applied' { [System.Drawing.Color]::FromArgb(56,189,248) }
            'Error' { [System.Drawing.Color]::FromArgb(251,113,133) }
            default { [System.Drawing.Color]::FromArgb(148,163,184) }
        }
        $script:ExovanceFeedbackItem.Text = $Text
        $script:ExovanceFeedbackItem.ForeColor = $color
    }
}

# Structured diagnostics only. These functions never change device settings.
function Initialize-ExovanceLogSession {
    param([string]$Directory, [string]$AppPath, [switch]$Disabled)
    $script:ExovanceLogSession=$null
    if($Disabled){return}
    try {
        $id=(Get-Date -Format 'yyyyMMdd-HHmmss')+'-'+[guid]::NewGuid().ToString('N').Substring(0,8)
        $sessionDirectory=Join-Path $Directory $id
        $null=[IO.Directory]::CreateDirectory($sessionDirectory)
        $latest=Join-Path $Directory 'logging.txt'
        if([IO.File]::Exists($latest)) {
            $reader=[IO.File]::OpenText($latest)
            try {$first=$reader.ReadLine()} finally {$reader.Dispose()}
            if($first -notlike 'EXOVANCE LOG V2 | *') {
                # Keep the old append-only discovery log on the first upgrade.
                [IO.File]::Move($latest,(Join-Path $sessionDirectory 'legacy-logging.txt'))
            }
        }
        $hash='unknown';$coreHash='unknown'
        if($AppPath -and [IO.File]::Exists($AppPath)){
            $hash=(Get-FileHash -LiteralPath $AppPath -Algorithm SHA256).Hash
            $corePath=Join-Path (Split-Path -Parent $AppPath) 'Exovance.Core.ps1'
            if([IO.File]::Exists($corePath)){$coreHash=(Get-FileHash -LiteralPath $corePath -Algorithm SHA256).Hash}
        }
        $script:ExovanceLogSession=[pscustomobject]@{
            Host=([Environment]::OSVersion.VersionString+' | PowerShell '+$PSVersionTable.PSVersion+' '+$PSVersionTable.PSEdition+' | x64='+[Environment]::Is64BitProcess);Id=$id;Started=[DateTimeOffset]::Now.ToString('o');Updated='';AppHash=$hash;CoreHash=$coreHash
            Directory=$sessionDirectory;LatestPath=$latest;ReportPath=(Join-Path $sessionDirectory 'report.txt')
            EventsPath=(Join-Path $sessionDirectory 'events.jsonl');DiscoveryPath=(Join-Path $sessionDirectory 'discovery.txt')
            Events=[Collections.Generic.List[object]]::new();Actions=[Collections.Generic.List[object]]::new()
            ActiveAction=$null;Devices=@();LogicalCount=0;PhysicalCount=0;DiscoveryComplete=$false;Closed=$false;IoWarningShown=$false;IoError='';SeenDiscoveryLogErrors=[Collections.Generic.HashSet[string]]::new()
            PlatformSummary='';TopologySummary='';MouseThrottle='';ReservedCpuSets='';HealthCore0=@();HealthCollisions=@();HealthMsiOffCapable=@();RebootPendingDevices=@()
        }
        Write-ExovanceLogEvent -Level Info -Code SessionStarted -Stage Startup -Message 'Программа запущена. Применение настроек ещё не запускалось.'
        Save-ExovanceLogReport -ClaimLatest
    } catch {
        $script:ExovanceLogSession=$null
        Write-Warning ('Не удалось создать журнал Exovance: '+$_.Exception.Message)
    }
}

function Write-ExovanceLogEvent {
    param([ValidateSet('Info','Warning','Error')][string]$Level='Info', [string]$Code, [string]$Stage='Action', [string]$Message, [string]$DevicePath='', $Data=$null)
    $session=$script:ExovanceLogSession
    if($null -eq $session){return}
    try {
        $actionId=if($session.ActiveAction){$session.ActiveAction.Id}else{''}
        $event=[pscustomobject][ordered]@{Time=[DateTimeOffset]::Now.ToString('o');Session=$session.Id;Action=$actionId;Level=$Level;Code=$Code;Stage=$Stage;DevicePath=$DevicePath;Message=($Message -replace '[\x00-\x1f\x7f]',' ');Data=$Data}
        $session.Events.Add($event)
        if($session.ActiveAction -and $Code -eq 'SettingWriteAccepted'){$session.ActiveAction.Writes++}
        # Each run has its own file. No errors inferred from the word "failed" in discovery text.
        [IO.File]::AppendAllText($session.EventsPath,((ConvertTo-Json -InputObject $event -Depth 12 -Compress)+[Environment]::NewLine),[Text.UTF8Encoding]::new($false))
    } catch { Show-ExovanceLogIoWarning $_.Exception.Message }
}

function Show-ExovanceLogIoWarning {
    param([string]$Message)
    if($null -eq $script:ExovanceLogSession -or -not $script:ExovanceLogSession.IoWarningShown) {
        if($null -ne $script:ExovanceLogSession){$script:ExovanceLogSession.IoWarningShown=$true;$script:ExovanceLogSession.IoError=$Message}
        Write-Warning ('Журнал Exovance недоступен: '+$Message)
        if($null -ne $script:ExovanceLogBadge){try{$script:ExovanceLogBadge.Text='Logs: write error';$script:ExovanceLogBadge.ForeColor=[Drawing.Color]::FromArgb(255,126,145)}catch{}}
    }
}

function Set-ExovanceLogEnvironmentContext {
    param([string]$PlatformSummary='', [string]$TopologySummary='')
    $s=$script:ExovanceLogSession
    if($null -eq $s){return}
    if(-not [string]::IsNullOrWhiteSpace($PlatformSummary)){$s.PlatformSummary=$PlatformSummary}
    if(-not [string]::IsNullOrWhiteSpace($TopologySummary)){$s.TopologySummary=$TopologySummary}
    Write-ExovanceLogEvent -Level Info -Code EnvironmentContext -Stage Discovery -Message 'Зафиксирован профиль платформы и топология CPU.' -Data ([ordered]@{Platform=$s.PlatformSummary;Topology=$s.TopologySummary})
    Save-ExovanceLogReport
}

function Start-ExovanceLoggedAction {
    param([string]$Name)
    $s=$script:ExovanceLogSession
    if($null -eq $s){return}
    if($s.ActiveAction){Complete-ExovanceLoggedAction -State Error -Text 'Предыдущее действие не завершено.'}
    Save-ExovanceLogReport # Drain diagnostics from the previous action before assigning a new ID.
    $action=[pscustomobject]@{Id=[guid]::NewGuid().ToString('N').Substring(0,8);Name=$Name;Started=[DateTimeOffset]::Now.ToString('o');StartedSw=[Diagnostics.Stopwatch]::StartNew();DurationMs=0;Finished='';Outcome='Выполняется';State='Working';Message='';Writes=0;ErrorsCount=0;Before=@();Changes=@();MouseThrottleBefore=$s.MouseThrottle;MouseThrottleAfter=''}
    $s.Actions.Add($action);$s.ActiveAction=$action
    Write-ExovanceLogEvent -Code ActionStarted -Message ('Начато: '+$Name)
    Save-ExovanceLogReport
}

function Complete-ExovanceLoggedAction {
    param([string]$State, [string]$Text)
    $s=$script:ExovanceLogSession
    if($null -eq $s -or $null -eq $s.ActiveAction){return}
    $action=$s.ActiveAction
    if($null -ne $action.StartedSw){try{$action.StartedSw.Stop();$action.DurationMs=[int][Math]::Round($action.StartedSw.Elapsed.TotalMilliseconds)}catch{}}
    $errors=@($s.Events | Where-Object {$_.Action -eq $action.Id -and $_.Level -eq 'Error'})
    $action.ErrorsCount=$errors.Count
    $action.State=$State;$action.Message=$Text;$action.Finished=[DateTimeOffset]::Now.ToString('o')
    $level='Info'
    if($State -eq 'Error' -or $errors.Count -gt 0){$action.Outcome='Завершено с ошибками; возможны частичные изменения';$level='Error'}
    elseif($State -eq 'Applied'){$action.Outcome='Действие завершено без зарегистрированных ошибок'}
    elseif($action.Writes -gt 0 -or $action.Changes.Count -gt 0){$action.Outcome='Результат не подтверждён; часть записей выполнена';$level='Warning'}
    else{$action.Outcome='Отменено / настройки устройств не записывались'}
    Write-ExovanceLogEvent -Level $level -Code ActionFinished -Message ($action.Name+': '+$action.Outcome) -Data ([ordered]@{State=$State;DurationMs=$action.DurationMs;WriteRequests=$action.Writes;ConfirmedChanges=$action.Changes.Count;ErrorsCount=$errors.Count;RebootPendingCount=@($s.RebootPendingDevices).Count;DriverVerified=$false;Details=$Text;Changes=$action.Changes})
    $s.ActiveAction=$null
    Save-ExovanceLogReport
}

function Write-ExovanceSettingAccepted {
    param([string]$DevicePath,[string]$Setting,[AllowNull()]$Value)
    if($null -eq $script:ExovanceLogSession){return}
    # API success is not presented as proof of effective ISR/DPC/RSS routing.
    $display=if($null -eq $Value){'<удалить / не задано>'}elseif($Value -is [byte[]]){'0x'+([BitConverter]::ToString($Value).Replace('-',''))}else{[string]$Value}
    Write-ExovanceLogEvent -Code SettingWriteAccepted -Stage Write -DevicePath $DevicePath -Message ($Setting+' = '+$display) -Data ([ordered]@{Setting=$Setting;Requested=$display;SetterReturnedSuccess=$true;RegistryCompared=$false;DriverVerified=$false})
}

function Format-ExovanceLogRegistryState {
    param([object]$State,[switch]$Affinity)
    if(-not $State.Present){return '<не задано>'}
    if($State.Value -is [byte[]]) {
        if($Affinity -and $State.Value.Length -le 8) {
            $bytes=[byte[]]::new(8);[Array]::Copy([byte[]]$State.Value,$bytes,$State.Value.Length)
            return '0x'+([BitConverter]::ToUInt64($bytes,0)).ToString('X')
        }
        return [BitConverter]::ToString($State.Value)
    }
    return [string]$State.Value
}

function Update-ExovanceDeviceLogSnapshot {
    param([System.Collections.IEnumerable]$Devices,[int]$LogicalCount,[int]$PhysicalCount,[switch]$Discovery,[ValidateSet('Before','After','Startup')][string]$Phase='Startup')
    $s=$script:ExovanceLogSession
    if($null -eq $s){return}
    $s.LogicalCount=$LogicalCount;$s.PhysicalCount=$PhysicalCount
    $rows=[Collections.Generic.List[object]]::new()
    $hasPciNative = [bool]('DeviceTweakerPciMsiNative' -as [type])
    $hasPowerNative = [bool]('ExovanceDevicePowerNative' -as [type])
    $hasMtNative = [bool]('ExovanceMouseThrottleNative' -as [type])
    $coreOwners = @{}
    $core0List = [Collections.Generic.List[string]]::new()
    $msiOffCapList = [Collections.Generic.List[string]]::new()
    $rebootList = [Collections.Generic.List[string]]::new()

    foreach($device in $Devices) {
        if($null -eq $device){continue}
        $network=$device.Category -eq 'Network'
        $writable=-not $network -or (Test-ExovanceNetworkWritable $device)
        $path=if($network -and $device.ConfigPath){[string]$device.ConfigPath}else{[string]$device.RegistryPath}
        $usbInfo = ''
        if($device.Category -eq 'USB') {
            $uParts = @()
            if($device.PSObject.Properties['UsbHeaderTitle'] -and -not [string]::IsNullOrWhiteSpace([string]$device.UsbHeaderTitle)){$uParts += [string]$device.UsbHeaderTitle}
            if($device.PSObject.Properties['UsbEndpointUsageLabel'] -and -not [string]::IsNullOrWhiteSpace([string]$device.UsbEndpointUsageLabel)){$uParts += [string]$device.UsbEndpointUsageLabel}
            $usbInfo = $uParts -join ' | '
        }
        $row=[pscustomobject][ordered]@{Name=[string]$device.DisplayName;Category=[string]$device.Category;Role=$(if($device.Category -eq 'USB' -and $device.Roles){$device.Roles -join '/'}else{[string]$device.Role});Path=$path;Writable=$writable;Mask='<не прочитано>';CPUs='<не прочитано>';Policy='<не прочитано>';MSI='<не прочитано>';Limit='<не прочитано>';Priority='<не прочитано>';HardwareMSI='';LiveIrq='';RebootRequired=$false;PowerSaving='';UsbInfo=$usbInfo;RSS='';ClassPath=$(if($network){[string]$device.RegistryPath}else{''});ReadError=''}
        try {
            $affinity=$path.TrimEnd('\')+'\Device Parameters\Interrupt Management\Affinity Policy'
            $msi=$path.TrimEnd('\')+'\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties'
            $row.Mask=Format-ExovanceLogRegistryState (Get-ExovanceRegistryState $affinity 'AssignmentSetOverride') -Affinity
            $row.CPUs=Convert-ExovanceLogMaskToCpuList $row.Mask
            $row.Policy=Format-ExovanceLogRegistryState (Get-ExovanceRegistryState $affinity 'DevicePolicy')
            $row.Priority=Format-ExovanceLogRegistryState (Get-ExovanceRegistryState $affinity 'DevicePriority')
            $row.MSI=Format-ExovanceLogRegistryState (Get-ExovanceRegistryState $msi 'MSISupported')
            $row.Limit=Format-ExovanceLogRegistryState (Get-ExovanceRegistryState $msi 'MessageNumberLimit')
            if($network) {
                $rssValues=foreach($keyword in (Get-ExovanceRssKeywords)) {
                    $keyword+'='+(Format-ExovanceLogRegistryState (Get-ExovanceRegistryState $device.RegistryPath $keyword))
                }
                $row.RSS='RSS: '+($rssValues -join '; ')
            }
        } catch {
            $row.ReadError=$_.Exception.Message
            Write-ExovanceLogEvent -Level Warning -Code SnapshotReadUnavailable -Stage Snapshot -DevicePath $path -Message ($row.Name+': не удалось полностью прочитать текущие значения') -Data $row.ReadError
        }
        $isRealPciPath = ($path -match '(?i)\\Enum\\PCI\\VEN_[0-9A-F]{4}&DEV_[0-9A-F]{4}')
        if($hasPciNative -and $isRealPciPath) {
            try {
                $mi = [DeviceTweakerPciMsiNative]::QueryByPath($path)
                if($null -ne $mi) {
                    if($mi.Known -and -not [string]::IsNullOrWhiteSpace([string]$mi.SummaryText)) { $row.HardwareMSI = [string]$mi.HardwareText }
                    if($mi.LiveIrqKnown -and -not [string]::IsNullOrWhiteSpace([string]$mi.LiveIrqModeText)) { $row.LiveIrq = [string]$mi.LiveIrqModeText + " / " + $mi.ResourceSource }
                    if(-not $mi.LiveIrqKnown -and $mi.ResourceSource) { $row.LiveIrq = 'IRQ ? / ' + $mi.ResourceSource }
                    if($mi.Known -and ($mi.SupportsMsi -or $mi.SupportsMsiX)) {
                        if($mi.LiveIrqKnown -and (-not $mi.LiveIrqIsMessage)) { [void]$msiOffCapList.Add($row.Name) }
                        if($row.MSI -eq '1' -and $mi.LiveIrqKnown -and (-not $mi.LiveIrqIsMessage)) {
                            $row.RebootRequired = $true
                            [void]$rebootList.Add($row.Name)
                        }
                    }
                }
            } catch { }
        }
        if($hasPowerNative -and $isRealPciPath -and ($device.Category -eq 'USB' -or ($network -and $writable))) {
            try {
                $pwrOn = $false
                if([ExovanceDevicePowerNative]::TryGetPowerSaving($path, [ref]$pwrOn)) {
                    $row.PowerSaving = if($pwrOn) { 'Enabled' } else { 'Disabled' }
                } else {
                    $row.PowerSaving = 'Not Exposed'
                }
            } catch { }
        }
        if($writable -and $row.Policy -eq '4' -and $row.Mask -match '^0x[0-9a-fA-F]{1,16}$') {
            $pinnedCpus = Get-ExovanceAffinityCpuList -MaskValue $row.Mask -LogicalCount ([Math]::Max(1, $LogicalCount))
            foreach($cpuIdx in $pinnedCpus) {
                if($cpuIdx -eq 0 -and (-not $core0List.Contains($row.Name))) { [void]$core0List.Add($row.Name) }
                if(-not $coreOwners.ContainsKey($cpuIdx)) { $coreOwners[$cpuIdx] = [Collections.Generic.List[string]]::new() }
                if(-not $coreOwners[$cpuIdx].Contains($row.Name)) { [void]$coreOwners[$cpuIdx].Add($row.Name) }
            }
        }
        $rows.Add($row)
        if($Discovery -and -not $writable) {
            Write-ExovanceLogEvent -Code NetworkReadOnly -Stage Discovery -DevicePath $path -Message ($row.Name+': виртуальный, не-PCI или неподтверждённый адаптер; новые IRQ/MSI/RSS записи исключены')
        }
    }
    $s.Devices=$rows.ToArray()
    $s.HealthCore0 = $core0List.ToArray()
    $s.HealthMsiOffCapable = $msiOffCapList.ToArray()
    $s.RebootPendingDevices = $rebootList.ToArray()
    $collList = [Collections.Generic.List[string]]::new()
    foreach($cpuK in ($coreOwners.Keys | Sort-Object)) {
        if($coreOwners[$cpuK].Count -gt 1) { [void]$collList.Add(('CPU '+$cpuK+': '+($coreOwners[$cpuK] -join ' + '))) }
    }
    $s.HealthCollisions = $collList.ToArray()

    if($hasMtNative) {
        try {
            $mtSup = [ExovanceMouseThrottleNative]::IsOsSupported()
            $mtSt = [ExovanceMouseThrottleNative]::ReadState()
            $s.MouseThrottle = if(-not $mtSup) { 'Не поддерживается ОС (нужна Win11 22H2 KB5028185+)' }
                               elseif($mtSt.Exists -and $mtSt.IsValid) { ($mtSt.PresetLabel+' (DWORD='+$mtSt.DurationMs+')') }
                               elseif($mtSt.Exists) { ('Некорректное значение ('+$mtSt.StatusText+')') }
                               else { 'Off (Windows default)' }
        } catch { }
    }
    if($hasPciNative -and [Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT) {
        try {
            $rk = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey('SYSTEM\CurrentControlSet\Control\Session Manager\kernel', $false)
            if($null -ne $rk) {
                try {
                    $rcBytes = $rk.GetValue('ReservedCpuSets', $null)
                    if($rcBytes -is [byte[]] -and $rcBytes.Length -gt 0) {
                        $pad = [byte[]]::new(8)
                        [Array]::Copy($rcBytes, $pad, [Math]::Min(8, $rcBytes.Length))
                        $rcMask = [BitConverter]::ToUInt64($pad, 0)
                        $rcHex = '0x' + $rcMask.ToString('X')
                        $s.ReservedCpuSets = $rcHex + ' (CPUs: ' + (Convert-ExovanceLogMaskToCpuList $rcHex) + ')'
                    } else { $s.ReservedCpuSets = '<не задано>' }
                } finally { $rk.Dispose() }
            }
        } catch { }
    }

    if($null -ne $s.ActiveAction) {
        if($Phase -eq 'Before'){$s.ActiveAction.Before=$s.Devices;$s.ActiveAction.MouseThrottleBefore=$s.MouseThrottle}
        if($Phase -eq 'After'){
            $s.ActiveAction.MouseThrottleAfter=$s.MouseThrottle
            $diffList = [Collections.Generic.List[object]]::new()
            foreach($ch in @(Compare-ExovanceLogSnapshots -Before $s.ActiveAction.Before -After $s.Devices)){[void]$diffList.Add($ch)}
            if((-not [string]::IsNullOrWhiteSpace($s.ActiveAction.MouseThrottleBefore)) -and (-not [string]::IsNullOrWhiteSpace($s.ActiveAction.MouseThrottleAfter)) -and ($s.ActiveAction.MouseThrottleBefore -cne $s.ActiveAction.MouseThrottleAfter)) {
                [void]$diffList.Add([pscustomobject]@{Device='Windows Mouse Input (HKCU)';Path='HKCU:\Control Panel\Mouse';Setting='MouseThrottle';Before=$s.ActiveAction.MouseThrottleBefore;After=$s.ActiveAction.MouseThrottleAfter})
            }
            $s.ActiveAction.Changes=$diffList.ToArray()
        }
    }
    if($Discovery){$s.DiscoveryComplete=$true}
    Write-ExovanceLogEvent -Code DeviceSnapshot -Stage Snapshot -Message 'Прочитаны значения реестра; это не подтверждение маршрутизации драйвером.' -Data ([ordered]@{Phase=$Phase;Devices=$s.Devices})
    Save-ExovanceLogReport
}

function Get-ExovanceLogReport {
    param([object]$Session=$script:ExovanceLogSession)
    if($null -eq $Session){return 'Журнал отключён или не был создан.'}
    $errors=@($Session.Events|Where-Object {$_.Level -eq 'Error'})
    $warnings=@($Session.Events|Where-Object {$_.Level -eq 'Warning'})
    $status=if($Session.IoWarningShown){'НЕПОЛНЫЙ ЖУРНАЛ — ОШИБКА СОХРАНЕНИЯ'}elseif($errors.Count -gt 0){'ЕСТЬ ЗАРЕГИСТРИРОВАННЫЕ ОШИБКИ'}elseif($Session.ActiveAction){'ДЕЙСТВИЕ ВЫПОЛНЯЕТСЯ'}elseif($warnings.Count -gt 0){'ЕСТЬ ЗАМЕЧАНИЯ — ПРОЧИТАЙ ПОДРОБНОСТИ'}elseif($Session.Actions.Count -eq 0){'ТОЛЬКО ЗАПУСК — ПРИМЕНЕНИЕ НЕ ЗАПУСКАЛОСЬ'}else{'ЗАРЕГИСТРИРОВАННЫХ ОШИБОК НЕТ'}
    $lines=[Collections.Generic.List[string]]::new()
    foreach($line in @(
        ('EXOVANCE LOG V2 | '+$Session.Id),('СОСТОЯНИЕ: '+$status),
        ('Записей уровня Ошибка: {0}; Предупреждение: {1}' -f $errors.Count,$warnings.Count),
        ('Начало: '+$Session.Started),('Обновлено: '+[DateTimeOffset]::Now.ToString('o')),
        ('Среда: '+$Session.Host),('SHA256 программы: '+$Session.AppHash),('SHA256 Core: '+$Session.CoreHash),('Ошибка сохранения журнала: '+$Session.IoError),
        ('CPU: логических={0}; физических={1}; снимок устройств завершён={2}' -f $Session.LogicalCount,$Session.PhysicalCount,$Session.DiscoveryComplete)
    )){$lines.Add($line)}
    if($Session.PlatformSummary){$lines.Add('Платформа: '+$Session.PlatformSummary)}
    if($Session.TopologySummary){$lines.Add('Топология CPU: '+$Session.TopologySummary)}
    if($Session.MouseThrottle){$lines.Add('Mouse Throttle (Win11 HKCU): '+$Session.MouseThrottle)}
    if($Session.ReservedCpuSets){$lines.Add('ReservedCpuSets: '+$Session.ReservedCpuSets)}
    if($Session.DiscoveryComplete -or @($Session.HealthCore0).Count -gt 0 -or @($Session.HealthCollisions).Count -gt 0 -or @($Session.RebootPendingDevices).Count -gt 0) {
        $lines.Add('');$lines.Add('БЫСТРАЯ ДИАГНОСТИКА ЗДОРОВЬЯ (CORE 0 / КОЛЛИЗИИ / LIVE IRQ / REBOOT)')
        $lines.Add('  Core 0 (BSP) закреплены: ' + $(if(@($Session.HealthCore0).Count -gt 0){($Session.HealthCore0 -join ', ')}else{'чисто (0 устройств)'}))
        $lines.Add('  Коллизии ядер (2+ устройства на одном CPU): ' + $(if(@($Session.HealthCollisions).Count -gt 0){($Session.HealthCollisions -join ' | ')}else{'нет (0)'}))
        $lines.Add('  INTx у устройств с поддержкой MSI по данным PnP: ' + $(if(@($Session.HealthMsiOffCapable).Count -gt 0){($Session.HealthMsiOffCapable -join ', ')}else{'нет (0)'}))
        $lines.Add('  Проверьте после перезагрузки (MSI разрешён, PnP показывает INTx): ' + $(if(@($Session.RebootPendingDevices).Count -gt 0){($Session.RebootPendingDevices -join ', ')}else{'нет (0)'}))
    }
    $lines.Add('');$lines.Add('ОШИБКИ И ПРЕДУПРЕЖДЕНИЯ')
    if($errors.Count+$warnings.Count -eq 0){$lines.Add('Нет зарегистрированных записей этих уровней.')}
    foreach($event in @($Session.Events|Where-Object {$_.Level -ne 'Info'})){
        $extraErr = ''
        if($null -ne $event.Data -and $event.Data -is [System.Collections.IDictionary]) {
            $ecParts = @()
            if($event.Data.Contains('ErrorCode') -and $event.Data['ErrorCode']){$ecParts += ('Code='+$event.Data['ErrorCode'])}
            if($event.Data.Contains('ExceptionType') -and $event.Data['ExceptionType']){$ecParts += ('Type='+$event.Data['ExceptionType'])}
            if($ecParts.Count -gt 0){$extraErr = ' [' + ($ecParts -join '; ') + ']'}
        }
        $lines.Add(('[{0}] {1} | {2} | {3}{4}' -f $event.Level,$event.Time,$event.Code,$event.Message,$extraErr))
        if($event.DevicePath){$lines.Add('  '+$event.DevicePath)}
    }
    $lines.Add('');$lines.Add('ДЕЙСТВИЯ ЭТОГО СЕАНСА')
    if($Session.Actions.Count -eq 0){$lines.Add('Apply / Auto / Alternate / Backup / Reset не запускались.')}
    foreach($action in $Session.Actions){
        $durPart = if($action.PSObject.Properties['DurationMs'] -and [int]$action.DurationMs -gt 0){' | длительность: '+$action.DurationMs+' мс'}else{''}
        $diffPart = ' | отличий до/после: ' + @($action.Changes).Count
        $lines.Add(('{0} | {1} | успешных запросов: {2}{3}{4} | {5}' -f $action.Name,$action.Outcome,$action.Writes,$diffPart,$durPart,$action.Message))
    }
    if($Session.Actions.Count -gt 0) {
        $latestAction=$Session.Actions[$Session.Actions.Count-1]
        $lines.Add('');$lines.Add('ИЗМЕНЕНИЯ ПОСЛЕДНЕГО ДЕЙСТВИЯ — по прочитанным значениям реестра/WMI')
        if($latestAction.Changes.Count -eq 0){$lines.Add('Различий в охваченных читаемых параметрах не зафиксировано. Это не доказательство отсутствия других изменений.')}
        foreach($change in $latestAction.Changes){$lines.Add(('{0} | {1}: {2} -> {3}' -f $change.Device,$change.Setting,$change.Before,$change.After))}
    }
    $lines.Add('');$lines.Add('СНИМОК УСТРОЙСТВ И ПРОЧИТАННЫХ ПАРАМЕТРОВ')
    foreach($device in $Session.Devices){
        $access=if($device.Writable){'доступен для настройки'}else{'ТОЛЬКО ПРОСМОТР — новые аппаратные записи запрещены'}
        $lines.Add(('{0} [{1}/{2}] — {3}' -f $device.Name,$device.Category,$device.Role,$access))
        $lines.Add(('  IRQ mask={0}; логические CPU={1}; policy={2}; priority={3}; MSI={4}; MessageNumberLimit={5}' -f $device.Mask,$device.CPUs,$device.Policy,$device.Priority,$device.MSI,$device.Limit))
        $extParts = @()
        if($device.PSObject.Properties['HardwareMSI'] -and $device.HardwareMSI){$extParts += ('HW-MSI='+$device.HardwareMSI)}
        if($device.PSObject.Properties['LiveIrq'] -and $device.LiveIrq){$extParts += ('LiveIRQ='+$device.LiveIrq)}
        if($device.PSObject.Properties['RebootRequired'] -and $device.RebootRequired){$extParts += '[ТРЕБУЕТСЯ ПЕРЕЗАГРУЗКА: реестр=MSI, живой IRQ=Line]'}
        if($device.PSObject.Properties['PowerSaving'] -and $device.PowerSaving){$extParts += ('PowerSaving='+$device.PowerSaving)}
        if($extParts.Count -gt 0){$lines.Add('  ' + ($extParts -join '; '))}
        if($device.PSObject.Properties['UsbInfo'] -and $device.UsbInfo){$lines.Add('  USB: ' + $device.UsbInfo)}
        if($device.RSS){$lines.Add('  '+$device.RSS)}
        $lines.Add('  '+$device.Path)
        if($device.Category -eq 'Network'){$lines.Add('  RSS class path: '+$device.ClassPath)}
        if($device.ReadError){$lines.Add('  Не полностью прочитано: '+$device.ReadError)}
    }
    $lines.Add('');$lines.Add('СОБЫТИЯ И ПРИНЯТЫЕ ЗАПРОСЫ ЗАПИСИ')
    foreach($event in $Session.Events){if($event.Code -ne 'DeviceSnapshot'){$lines.Add(('{0} [{1}] {2}/{3} | {4} | {5}' -f $event.Time,$event.Level,$event.Stage,$event.Code,$event.DevicePath,$event.Message))}}
    $lines.Add('');$lines.Add('ПРИМЕЧАНИЯ')
    $lines.Add('Область отчёта: Apply / Auto / Alternate / Backup / Reset и обнаружение устройств. Другие служебные операции могут иметь собственную диагностику.')
    $lines.Add('Успех функции записи и значения реестра не доказывают фактическую маршрутизацию ISR/DPC/RSS драйвером. Проверка задержек и производительности не выполнялась.')
    $lines.Add('IRQ policy: 0=MachineDefault; 1=AllCloseProcessors; 2=OneCloseProcessor; 3=AllProcessors; 4=SpecCPU; 5=SpreadMessages. MSI: 1=включено, 0=выключено; <не задано> не равно 0.')
    $lines.Add('Пропуск виртуальных адаптеров и дополнительных HID-интерфейсов сам по себе не является ошибкой.')
    $lines.Add('Частота по bInterval — расчёт USB-дескриптора, а не измерение текущей частоты опроса.')
    $lines.Add('MessageNumberLimit=<не задано> означает отсутствие явного ограничения в реестре, а не бесконечное число векторов.')
    $lines.Add('JSON-события: '+$Session.EventsPath);$lines.Add('Полное обнаружение: '+$Session.DiscoveryPath);$lines.Add('Отчёт сеанса: '+$Session.ReportPath)
    return $lines -join [Environment]::NewLine
}

function Save-ExovanceLogReport {
    param([switch]$ClaimLatest)
    $s=$script:ExovanceLogSession
    if($null -eq $s){return}
    try {
        $queue=$null
        if($null -ne $script:DeviceTweakerAsyncLogState){$queue=$script:DeviceTweakerAsyncLogState.Errors}
        if($null -ne $queue) {
            $issue=$null
            while($queue.TryDequeue([ref]$issue)) {
                if($s.SeenDiscoveryLogErrors.Add([string]$issue)) { Write-ExovanceLogEvent -Level Warning -Code DiscoveryLogWriteFailed -Stage Logging -Message ('Часть подробного журнала могла не сохраниться: '+[string]$issue) }
                $issue=$null
            }
        }
        $shieldType='WinFormsUnhandledExceptionShield' -as [type]
        if($null -ne $shieldType) {
            $uiErrors=$shieldType::Diagnostics
            $uiIssue=$null
            while($uiErrors.TryDequeue([ref]$uiIssue)) {
                Write-ExovanceLogEvent -Level Error -Code UnhandledUiException -Stage UI -Message $uiIssue
                $uiIssue=$null
            }
        }
        $report=Get-ExovanceLogReport $s
        # Per-session history stays available even if another instance owns logging.txt.
        foreach($path in @($s.ReportPath,$s.LatestPath)) {
            if($path -eq $s.LatestPath -and -not $ClaimLatest -and [IO.File]::Exists($path)) {
                $reader=[IO.File]::OpenText($path)
                try{$owner=$reader.ReadLine()}finally{$reader.Dispose()}
                if($owner -ne ('EXOVANCE LOG V2 | '+$s.Id)){continue}
            }
            $temp=$path+'.'+[guid]::NewGuid().ToString('N')+'.tmp'
            $backup=$temp+'.bak'
            try {
                [IO.File]::WriteAllText($temp,$report,[Text.UTF8Encoding]::new($false))
                if([IO.File]::Exists($path)){[IO.File]::Replace($temp,$path,$backup)}else{[IO.File]::Move($temp,$path)}
            } finally {
                if([IO.File]::Exists($temp)){[IO.File]::Delete($temp)}
                if([IO.File]::Exists($backup)){[IO.File]::Delete($backup)}
            }
        }
        if($null -ne $script:ExovanceLogBadge) {
            $errors=@($s.Events|Where-Object {$_.Level -eq 'Error'}).Count
            $warnings=@($s.Events|Where-Object {$_.Level -eq 'Warning'}).Count
            $script:ExovanceLogBadge.Text=if($s.IoWarningShown){'Logs: write error'}elseif($s.ActiveAction){'Logs: working'}elseif($errors){'Logs: errors'}elseif($warnings){'Logs: notes'}elseif($s.Actions.Count -eq 0){'Logs: ready'}else{'Logs: clean'}
            $script:ExovanceLogBadge.ForeColor=if($errors -or $s.IoWarningShown){[Drawing.Color]::FromArgb(255,126,145)}elseif($warnings){[Drawing.Color]::FromArgb(255,200,113)}else{[Drawing.Color]::FromArgb(83,235,195)}
        }
    } catch { Show-ExovanceLogIoWarning $_.Exception.Message }
}

function Close-ExovanceLogSession {
    $s=$script:ExovanceLogSession
    if($null -eq $s -or $s.Closed){return}
    if($s.ActiveAction){Complete-ExovanceLoggedAction Error 'Программа закрывается с незавершённым действием.'}
    Write-ExovanceLogEvent -Code SessionClosed -Stage Shutdown -Message 'Сеанс закрыт.'
    $s.Closed=$true
    Save-ExovanceLogReport
}

function Write-ExovanceDialogLog {
    param([object]$Icon,[string]$Title,[string]$Message)
    $level=if([string]$Icon -match '^(?i:Error|Hand|Stop|16)$'){'Error'}elseif([string]$Icon -match '^(?i:Warning|Exclamation|48)$'){'Warning'}else{''}
    if($level -ne '') {
        Write-ExovanceLogEvent -Level $level -Code DialogDiagnostic -Stage Dialog -Message ($Title+': '+$Message)
        Save-ExovanceLogReport
    }
}

function Compare-ExovanceLogSnapshots {
    param([object[]]$Before,[object[]]$After)
    $lookup=@{}
    foreach($row in $Before){$lookup[([string]$row.Path+'|'+[string]$row.Category+'|'+[string]$row.Name)]=$row}
    foreach($row in $After) {
        $old=$lookup[([string]$row.Path+'|'+[string]$row.Category+'|'+[string]$row.Name)]
        if($null -eq $old -or $old.ReadError -or $row.ReadError){continue}
        foreach($field in @('Mask','Policy','Priority','MSI','Limit','RSS','PowerSaving')) {
            if($field -eq 'PowerSaving' -and ([string]::IsNullOrWhiteSpace([string]$old.$field) -or [string]::IsNullOrWhiteSpace([string]$row.$field))){continue}
            if([string]$old.$field -cne [string]$row.$field){[pscustomobject]@{Device=$row.Name;Path=$row.Path;Setting=$field;Before=[string]$old.$field;After=[string]$row.$field}}
        }
    }
}

function Convert-ExovanceLogMaskToCpuList {
    param([string]$Mask)
    if($Mask -notmatch '^0x[0-9a-fA-F]{1,16}$'){return '<не задано / недоступно>'}
    [uint64]$value=[Convert]::ToUInt64($Mask.Substring(2),16)
    $cpus=@(for($cpu=0;$cpu -lt 64;$cpu++){if(($value -band ([uint64]1 -shl $cpu)) -ne 0){$cpu}})
    if($cpus.Count -eq 0){return '<пустая маска>'}
    return $cpus -join ', '
}

function Resolve-ExovanceMsiLimit {
    param([AllowNull()][object]$Value, [string]$DeviceName = '')
    if ($null -eq $Value) { return [pscustomobject]@{ Valid = $true; Value = $null; Error = '' } }
    $text = ([string]$Value).Trim()
    if ([string]::IsNullOrWhiteSpace($text) -or $text -ieq 'Unlimited' -or $text -eq '0') {
        return [pscustomobject]@{ Valid = $true; Value = $null; Error = '' }
    }
    $parsed = 0
    if (-not [int]::TryParse($text, [System.Globalization.NumberStyles]::Integer, [System.Globalization.CultureInfo]::InvariantCulture, [ref]$parsed)) {
        $label = if ([string]::IsNullOrWhiteSpace($DeviceName)) { 'Device' } else { $DeviceName }
        return [pscustomobject]@{ Valid = $false; Value = $null; Error = ("Invalid MSI MessageNumberLimit '{0}' for {1}. Enter 'Unlimited', empty, 0, or an integer between 1 and 2048." -f $text, $label) }
    }
    if ($parsed -lt 0 -or $parsed -gt 2048) {
        $label = if ([string]::IsNullOrWhiteSpace($DeviceName)) { 'Device' } else { $DeviceName }
        return [pscustomobject]@{ Valid = $false; Value = $null; Error = ("MSI MessageNumberLimit '{0}' for {1} is out of range (allowed: 1..2048, or 0/Unlimited)." -f $parsed, $label) }
    }
    if ($parsed -eq 0) { return [pscustomobject]@{ Valid = $true; Value = $null; Error = '' } }
    return [pscustomobject]@{ Valid = $true; Value = [int]$parsed; Error = '' }
}

function Get-ExovanceAffinityCpuList {
    param(
        [Alias('HexMask')][AllowNull()][object]$MaskValue,
        [int]$LogicalCount = 64
    )
    if ($null -eq $MaskValue) { return @() }
    [uint64]$mask = 0
    if ($MaskValue -is [uint64]) {
        $mask = $MaskValue
    } elseif ($MaskValue -is [int] -or $MaskValue -is [uint32] -or $MaskValue -is [int64] -or $MaskValue -is [byte] -or $MaskValue -is [int16] -or $MaskValue -is [uint16]) {
        if ([int64]$MaskValue -lt 0) { return @() }
        $mask = [uint64]$MaskValue
    } else {
        $s = ([string]$MaskValue).Trim()
        if ($s -match '^(?i)0x') { $s = $s.Substring(2) }
        if ([string]::IsNullOrWhiteSpace($s)) { return @() }
        if (-not [uint64]::TryParse($s, [System.Globalization.NumberStyles]::HexNumber, [System.Globalization.CultureInfo]::InvariantCulture, [ref]$mask)) { return @() }
    }
    if ($mask -eq 0) { return @() }
    $limit = [Math]::Max(0, [Math]::Min(64, $LogicalCount))
    $cpus = [System.Collections.Generic.List[int]]::new()
    for ($b = 0; $b -lt $limit; $b++) {
        if (($mask -band ([uint64]1 -shl $b)) -ne 0) { [void]$cpus.Add($b) }
    }
    return $cpus.ToArray()
}

function Get-ExovancePolicyDisplayName {
    param([AllowNull()][object]$Policy)
    if ($null -eq $Policy -or [string]::IsNullOrWhiteSpace([string]$Policy)) { return 'Default' }
    $p = 0
    if (-not [int]::TryParse(([string]$Policy).Trim(), [ref]$p)) { return ([string]$Policy).Trim() }
    switch ($p) {
        0 { return 'MachineDefault (0)' }
        1 { return 'AllCloseProc (1)' }
        2 { return 'OneCloseProc (2)' }
        3 { return 'AllProc (3)' }
        4 { return 'SpecCPU (4)' }
        5 { return 'SpreadMsgs (5)' }
        default { return ('Policy ' + $p) }
    }
}


function Assert-ExovanceRssProfile {
    param([string]$RegistryPath)
        $profile = Get-ExovanceRegistryState -RegistryPath $RegistryPath -Name '*RSSProfile'
        $profileNum = 0
        if ($profile.Present -and [int]::TryParse([string]$profile.Value, [ref]$profileNum) -and $profileNum -eq 6) { throw 'RSS Balanced manages processor selection; manual processor bounds are not supported. Choose a compatible RSS profile in adapter settings first.' }
}

function Assert-ExovanceMsiRequest {
    param($Capability, $Limit, [string]$DeviceName)
    if (-not $Capability.Started -or -not $Capability.Known -or -not ($Capability.SupportsMsi -or $Capability.SupportsMsiX)) {
        throw "$DeviceName - MSI support or running device could not be verified."
    }
    if ($null -eq $Limit) { return }
    if ($Limit -lt 1 -or $Limit -gt 2048 -or ($Capability.MaxMessages -gt 0 -and $Limit -gt $Capability.MaxMessages)) {
        throw "$DeviceName - message limit exceeds hardware or Windows bounds."
    }
    if (-not $Capability.SupportsMsiX -and $Limit -notin @(1,2,4,8,16)) {
        throw "$DeviceName - MSI accepts 1, 2, 4, 8 or 16 messages."
    }
}

function Assert-ExovanceBackup {
    param($Data)
    if ($Data.Devices -isnot [array] -or $Data.Devices.Count -eq 0 -or -not $Data.PSObject.Properties['ReservedCpuSets']) {
        throw 'Missing devices or ReservedCpuSets field.'
    }
    if ($Data.MouseThrottle -is [array]) { throw 'Invalid mouse throttle.' }
    if ($null -ne $Data.ReservedCpuSets) {
        if ($Data.ReservedCpuSets -isnot [string]) { throw 'Invalid ReservedCpuSets field.' }
        $raw = [Convert]::FromBase64String($Data.ReservedCpuSets)
        if ($raw.Length -ne 8) { throw 'Expected a single x64 CPU group mask.' }
        Assert-ExovanceAffinityMask -Mask ([BitConverter]::ToUInt64($raw,0)) -LogicalCount $script:cachedLogicalCount
    }
    if ($Data.PSObject.Properties['MouseThrottle'] -and $null -ne $Data.MouseThrottle -and
        [string]$Data.MouseThrottle -notmatch '^(?:[1-9]|1[0-9]|20)$') { throw 'Invalid mouse throttle.' }
    foreach ($row in $Data.Devices) {
        foreach ($field in @('Category','IRQ affinity mask','IRQ device policy','IRQ priority','MSIEnabled','MessageLimit')) {
            if (-not $row.PSObject.Properties[$field]) { throw "Missing field $field" }
        }
        foreach ($field in @('IRQ affinity mask','IRQ device policy','IRQ priority','MSIEnabled','MessageLimit')) {
            if ($row.$field -is [array]) { throw "Expected a scalar value in $field" }
        }
        if ($row.Category -eq 'Network') {
            if (-not $row.ConfigPath) { throw 'Network instance path missing.' }
            Assert-ExovanceRssSnapshot -Snapshot $row.ExovanceRss
        } elseif (-not $row.RegistryPath) { throw 'Device instance path missing.' }
        if ($null -ne $row.PowerSaving -and $row.PowerSaving -isnot [bool]) { throw 'Invalid WMI setting.' }
        if ($null -ne $row.MSIEnabled -and [string]$row.MSIEnabled -notmatch '^[01]$') { throw 'Invalid MSI flag.' }
        if ($null -ne $row.MessageLimit -and ([string]$row.MessageLimit -notmatch '^\d{1,4}$' -or [int]$row.MessageLimit -gt 2048)) { throw 'Invalid MSI limit.' }
        if ($null -ne $row.'IRQ priority' -and [string]$row.'IRQ priority' -notmatch '^[0-3]$') { throw 'Invalid priority.' }
        if ($null -ne $row.'IRQ device policy' -and [string]$row.'IRQ device policy' -notmatch '^[0-5]$') { throw 'Invalid policy.' }
        if ($row.'IRQ device policy' -eq 4 -and ($null -eq $row.'IRQ affinity mask' -or $row.'IRQ affinity mask' -match '^0x0+$')) {
            throw 'Specified processors require a nonempty mask.'
        }
        if ($null -ne $row.'IRQ affinity mask') {
            if ([string]$row.'IRQ affinity mask' -notmatch '^0x[0-9a-f]{1,16}$') { throw 'Invalid IRQ mask.' }
            $mask=[Convert]::ToUInt64($row.'IRQ affinity mask',16)
            if ($mask -ne 0) { Assert-ExovanceAffinityMask -Mask $mask -LogicalCount $script:cachedLogicalCount }
        }
    }
}

function Get-ExovanceRestoreTargets {
    param($Data, $Devices)
    Assert-ExovanceBackup $Data
    $targets = @{}
    foreach ($dev in (Get-ExovanceWritableDevices $Devices)) {
        $path = if ($dev.Category -eq 'Network') { $dev.ConfigPath } else { $dev.RegistryPath }
        if (-not $path) { continue }
        $key = Get-RelativeRegistryPath $path
        if (-not $key) { continue }
        $targets[$key] = $dev
    }
    $used = @{}
    foreach ($row in $Data.Devices) {
        $path = if ($row.Category -eq 'Network') { $row.ConfigPath } else { $row.RegistryPath }
        $key = Get-RelativeRegistryPath $path
        if (-not $key -or -not $targets.ContainsKey($key)) { throw "Unavailable or read-only device: $($row.DisplayName)" }
        $target = $targets[$key]
        if ($target.Category -ne $row.Category -or ($target.Category -eq 'Network' -and $target.Role -ne $row.Role)) { throw 'Device category or network driver changed.' }
        if ($used.ContainsKey($key)) { throw "Duplicate device in backup: $key" }
        $used[$key] = $true
        $target
    }
}

function Save-ExovanceBackup {
    param([string]$Path, $Data)
    Assert-ExovanceBackup $Data
    $id = (Get-Date -Format 'yyyyMMdd-HHmmss') + '-' + [guid]::NewGuid().ToString('N')
    $temp = "$Path.$id.tmp"
    try {
        $json = ConvertTo-Json -InputObject $Data -Depth 10 -ErrorAction Stop
        [IO.File]::WriteAllText($temp, $json, [Text.UTF8Encoding]::new($true))
        Assert-ExovanceBackup (ConvertFrom-Json -InputObject ([IO.File]::ReadAllText($temp)) -ErrorAction Stop)
        if ([IO.File]::Exists($Path)) { [IO.File]::Replace($temp,$Path,"$Path.$id.json") }
        else { [IO.File]::Move($temp,$Path) }
    } finally { if ([IO.File]::Exists($temp)) { [IO.File]::Delete($temp) } }
}

# A failed second write must not leave the first half of a device setting in effect.
function Set-ExovanceRegistryGroup {
    param([string]$Path, [object[]]$Changes)
    $original = [System.Collections.Generic.List[object]]::new()
    try {
        foreach ($change in $Changes) {
            $previous = Set-ExovanceRegistryState $Path $change -ReturnOriginal
            if ($null -ne $previous) { $original.Add($previous) }
        }
    } catch {
        $reason = $_.Exception.Message
        for ($i=$original.Count-1; $i -ge 0; $i--) {
            try { Set-ExovanceRegistryState $Path $original[$i] }
            catch { $reason += " / Rollback failed for $($original[$i].Name): $($_.Exception.Message)" }
        }
        throw $reason
    }
}

function Set-ExovanceAffinityPolicy {
    param([string]$Path, [int]$Policy, [byte[]]$Mask)
    if ($Policy -lt 0 -or $Policy -gt 5 -or (($Policy -eq 4) -ne ($Mask.Length -eq 8))) { throw 'Invalid policy/mask combination.' }
    Set-ExovanceRegistryGroup $Path @(
        [pscustomobject]@{Name='AssignmentSetOverride';Present=($Policy -eq 4);Kind='Binary';Value=$Mask}
        [pscustomobject]@{Name='DevicePolicy';Present=$true;Kind='DWord';Value=$Policy}
    )
}

# Comparisons include registry type and absence. Never coerce a missing value to 0.
function Test-ExovanceStateEqual {
    param($Left,$Right)
    if ($null -eq $Left -or $null -eq $Right -or $Left.Present -ne $Right.Present) { return $false }
    if (-not $Left.Present) { return $true }
    if ($Left.Kind -ne $Right.Kind -or $null -eq $Left.Value -or $null -eq $Right.Value) { return $false }
    switch ($Left.Kind) {
        Binary { return [Convert]::ToBase64String([byte[]]$Left.Value) -ceq [Convert]::ToBase64String([byte[]]$Right.Value) }
        MultiString { return [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($Left.Value,$Right.Value) }
        default { return [string]::Equals([string]$Left.Value,[string]$Right.Value,[StringComparison]::Ordinal) }
    }
}

function Get-ExovancePlanState {
    param($Entry)
    $name = $Entry.State.Name
    if ($Entry.Backend -eq 'Power') {
        $allow = $false
        if (-not [ExovanceDevicePowerNative]::TryGetPowerSaving($Entry.Path,[ref]$allow)) {
            throw "Could not read power state for $($Entry.Path)."
        }
        return [pscustomobject]@{Name=$name;Present=$true;Kind='Boolean';Value=$allow}
    }
    if ($Entry.Backend -eq 'Mouse') {
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Control Panel\Mouse')
        try {
            $value = if ($key) { $key.GetValue('RawMouseThrottleDuration',$null) }
            if ($null -ne $value -and $key.GetValueKind('RawMouseThrottleDuration') -ne 'DWord') { throw 'Unexpected mouse throttle type.' }
            return [pscustomobject]@{Name=$name;Present=($null -ne $value);Kind='DWord';Value=$value}
        } finally { if ($key) { $key.Dispose() } }
    }
    return Get-ExovanceRegistryState $Entry.Path $name
}

function Set-ExovancePlanState {
    param($Entry,$State)
    $errText = $null
    if ($Entry.Backend -eq 'Power') {
        # The WMI setter performs Put, Get and comparison on every matching instance.
        if (-not [ExovanceDevicePowerNative]::TrySetPowerSaving($Entry.Path,[bool]$State.Value,[ref]$errText)) { throw "Power saving: $errText" }
    } elseif ($Entry.Backend -eq 'Mouse' -and $State.Present) {
        # A previous driver value may be outside the editable presets. Preserve it exactly on rollback.
        $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Control Panel\Mouse')
        try { $key.SetValue('RawMouseThrottleDuration',[int]$State.Value,[Microsoft.Win32.RegistryValueKind]::DWord) }
        finally { if ($key) { $key.Dispose() } }
    } elseif ($Entry.Backend -eq 'Mouse') {
        if (-not [ExovanceMouseThrottleNative]::Apply($false,0,[ref]$errText)) { throw "Mouse throttle: $errText" }
    } else {
        Set-ExovanceRegistryState $Entry.Path $State
    }
    if (-not (Test-ExovanceStateEqual (Get-ExovancePlanState $Entry) $State)) {
        throw "Readback mismatch for $($Entry.Path) / $($State.Name)"
    }
}

function Invoke-ExovanceRestorePlan {
    param([object[]]$Plan)
    $ErrorActionPreference = 'Stop'
    $pending = [Collections.Generic.List[object]]::new()
    $attempted = [Collections.Generic.List[object]]::new()
    $seen = @{}
    if (@($Plan | Where-Object { $_.Backend -eq 'Power' }).Count) { [ExovanceDevicePowerNative]::Warmup($true) }
    foreach ($entry in $Plan) {
        $id = "$($entry.Backend)|$($entry.Path)|$($entry.State.Name)"
        if (-not $entry.Path -or -not $entry.State.Name -or $seen.ContainsKey($id)) { throw "Invalid or duplicate restore target $id" }
        $seen[$id] = $true
        $old = Get-ExovancePlanState $entry
        if ($null -ne $entry.Original -and -not (Test-ExovanceStateEqual $old $entry.Original)) {
            throw "Setting changed since preview. Open the plan again. $id"
        }
        if (Test-ExovanceStateEqual $old $entry.State) { continue }
        if ($old.Present -and ($null -eq $old.Value -or $old.Kind -notin @('Binary','DWord','QWord','String','ExpandString','MultiString','Boolean'))) {
            throw "Cannot preserve original value for $id"
        }
        $pending.Add([pscustomobject]@{Target=$entry;Previous=$old})
    }
    try {
        foreach ($item in $pending) {
            $target = $item.Target
            if (-not (Test-ExovanceStateEqual (Get-ExovancePlanState $target) $item.Previous)) {
                throw "Concurrent change to $($target.State.Name) at $($target.Path)"
            }
            $attempted.Add($item)
            Set-ExovancePlanState $target $target.State
        }
    } catch {
        $cause = $_.Exception.Message
        $failures = [Collections.Generic.List[string]]::new()
        for ($i=$attempted.Count-1; $i -ge 0; $i--) {
            $item = $attempted[$i]
            try {
                # A writer can fail after modifying the target. Include that target too.
                Set-ExovancePlanState $item.Target $item.Previous
            } catch { $failures.Add("$($item.Target.Path) / $($item.Previous.Name): $($_.Exception.Message)") }
        }
        if ($failures.Count) { throw "$cause / Rollback incomplete: $($failures -join ' | ')" }
        throw "$cause / Rollback verified for $($attempted.Count) attempted settings."
    } finally {
        if ($script:StartupModel -and @($Plan | Where-Object { $_.State.Name -eq 'ReservedCpuSets' }).Count) {
            $script:StartupModel.ReservedCpuSetsSnapshotLoaded = $false
        }
    }
}

function Restore-ExovanceInterruptSettings {
    param([string]$Path, $Row, [Collections.Generic.List[object]]$Plan)
    $interrupt = $Path.TrimEnd('\') + '\Device Parameters\Interrupt Management'
    $bytes = if ($null -ne $Row.'IRQ affinity mask') {
        ,([BitConverter]::GetBytes([Convert]::ToUInt64($Row.'IRQ affinity mask',16)))
    }
    $standalone = $null -eq $Plan
    if ($standalone) { $Plan = [Collections.Generic.List[object]]::new() }
    $affinity = "$interrupt\Affinity Policy"
    $msi = "$interrupt\MessageSignaledInterruptProperties"
    foreach ($state in @(
        [pscustomobject]@{Name='AssignmentSetOverride';Present=($null -ne $bytes);Kind='Binary';Value=$bytes}
        [pscustomobject]@{Name='DevicePolicy';Present=($null -ne $Row.'IRQ device policy');Kind='DWord';Value=$Row.'IRQ device policy'}
        [pscustomobject]@{Name='DevicePriority';Present=($null -ne $Row.'IRQ priority');Kind='DWord';Value=$Row.'IRQ priority'}
    )) { $Plan.Add([pscustomobject]@{Path=$affinity;State=$state}) }
    foreach ($state in @(
        [pscustomobject]@{Name='MSISupported';Present=($null -ne $Row.MSIEnabled);Kind='DWord';Value=$Row.MSIEnabled}
        [pscustomobject]@{Name='MessageNumberLimit';Present=($null -ne $Row.MessageLimit);Kind='DWord';Value=$Row.MessageLimit}
    )) { $Plan.Add([pscustomobject]@{Path=$msi;State=$state}) }
    if ($standalone) { Invoke-ExovanceRestorePlan -Plan $Plan.ToArray() }
}
