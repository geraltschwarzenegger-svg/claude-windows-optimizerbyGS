namespace Exovance.UI;

public enum UiLanguage
{
    Ru,
    En
}

public static class UiStrings
{
    private static readonly Dictionary<string, (string Ru, string En)> Table = new(StringComparer.Ordinal)
    {
        ["AppTitle"] = ("EXOVANCE DEVICE TWEAKER 3.0 (.NET 10 Native)", "EXOVANCE DEVICE TWEAKER 3.0 (.NET 10 Native)"),
        ["Subtitle"] = ("Чистый user-mode | PerMonitorV2 | Глубокий xHCI, топология CPU и транзакционный откат", "Pure user-mode | PerMonitorV2 | Deep xHCI, CPU Topology & Transactional Rollback"),
        ["TabDevices"] = ("Устройства и IRQ", "Devices & IRQ"),
        ["TabCoreMap"] = ("Карта ядер (Core Map)", "Core Map"),
        ["TabXhci"] = ("xHCI Глубокий Инспектор", "xHCI Deep Inspector"),
        ["TabRawInput"] = ("Raw Input (Мышь Hz)", "Raw Input (Mouse Hz)"),
        ["TabNetwork"] = ("Сеть и Драйверы (RSS)", "Network & Drivers (RSS)"),
        ["BtnApply"] = ("Применить", "Apply"),
        ["BtnRefresh"] = ("Обновить (F5)", "Refresh (F5)"),
        ["BtnAuto"] = ("Авто-оптимизация", "Auto Optimization"),
        ["BtnAudit"] = ("Аудит", "Audit"),
        ["BtnBackup"] = ("Бэкап", "Backup"),
        ["BtnRestore"] = ("Восстановить", "Restore"),
        ["BtnReset"] = ("Сброс", "Reset"),
        ["BtnExport"] = ("Отчёт", "Export Log"),
        ["BtnStartRaw"] = ("Старт Raw Input", "Start Raw Input"),
        ["BtnStopRaw"] = ("Стоп Raw Input", "Stop Raw Input"),
        ["ProfileStandard"] = ("Профиль: Standard (Макс. изоляция)", "Profile: Standard (Max Isolation)"),
        ["ProfileCompact"] = ("Профиль: Compact (Мин. след по ядрам)", "Profile: Compact (Low Core Footprint)"),
        ["StatusScanning"] = ("Сканирование оборудования в фоне...", "Scanning hardware in background..."),
        ["StatusReady"] = ("Готово — изменения не применялись (pure user-mode)", "Ready — no changes applied (pure user-mode)"),
        ["AdminBadge"] = ("Администратор", "Administrator"),
        ["ReadOnlyBadge"] = ("Только чтение (нет прав админа)", "Read-Only (Not Elevated)"),
        ["SearchPlaceholder"] = ("Поиск по устройству, PCI ID, драйверу...", "Filter by device, PCI ID, driver...")
    };

    public static string Get(string key, UiLanguage lang)
    {
        if (Table.TryGetValue(key, out var pair))
        {
            return lang == UiLanguage.Ru ? pair.Ru : pair.En;
        }
        return key;
    }
}
