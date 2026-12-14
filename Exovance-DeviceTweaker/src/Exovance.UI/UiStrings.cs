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
        ["AppTitle"] = ("Exovance Device Tweaker 0.0.1", "Exovance Device Tweaker 0.0.1"),

        ["TabDevices"] = ("Устройства", "Devices"),
        ["TabCoreMap"] = ("Карта ядер", "Core map"),
        ["TabXhci"] = ("USB", "USB"),
        ["TabRawInput"] = ("Тест мыши", "Mouse test"),
        ["TabNetwork"] = ("Сеть", "Network"),
        ["BtnApply"] = ("Применить", "Apply"),
        ["BtnRefresh"] = ("Обновить", "Refresh"),
        ["BtnAuto"] = ("Автооптимизация", "Auto optimize"),
        ["BtnAudit"] = ("Аудит", "Audit"),
        ["BtnBackup"] = ("Копия", "Backup"),
        ["BtnRestore"] = ("Восстановить", "Restore"),
        ["BtnReset"] = ("Сброс", "Reset"),
        ["BtnExport"] = ("Отчёт", "Report"),
        ["BtnStartRaw"] = ("Старт Raw Input", "Start Raw Input"),
        ["BtnStopRaw"] = ("Стоп Raw Input", "Stop Raw Input"),
        ["ProfileStandard"] = ("Стандартный", "Standard"),
        ["ProfileCompact"] = ("Компактный", "Compact"),
        ["StatusScanning"] = ("Сканирование оборудования в фоне...", "Scanning hardware in background..."),
        ["StatusReady"] = ("Готово", "Ready"),
        ["AdminBadge"] = ("Администратор", "Administrator"),
        ["ReadOnlyBadge"] = ("Только чтение", "Read only"),
        ["SearchPlaceholder"] = ("Поиск по имени или ID", "Search by name or ID"),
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
