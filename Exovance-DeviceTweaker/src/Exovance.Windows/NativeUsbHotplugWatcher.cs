using System.Runtime.InteropServices;

namespace Exovance.Windows;

/// <summary>
/// Pure user-mode USB device arrival/removal watcher using CM_Register_Notification (cfgmgr32.dll).
/// Delivers non-blocking callbacks on arrival/removal of USB devices and hubs; cleanly unregisters on Dispose.
/// </summary>
public sealed class NativeUsbHotplugWatcher : IDisposable
{
    private const uint CmNotifyFilterFlagAllInterfaceClasses = 0x00000000;
    private const int CmNotifyFilterTypeDeviceInterface = 0;
    private const int CmNotifyActionDeviceInterfaceArrival = 0;
    private const int CmNotifyActionDeviceInterfaceRemoval = 1;

    // cfgmgr32.h: 4 DWORDs and a union whose largest member is WCHAR InstanceId[200].
    // Windows validates the full CM_NOTIFY_FILTER size, including for interface filters.
    [StructLayout(LayoutKind.Sequential, Size = 16 + 200 * 2)]
    private struct CmNotifyFilterDeviceInterface
    {
        public uint cbSize;
        public uint Flags;
        public int FilterType;
        public uint Reserved;
        public Guid ClassGuid;
    }

    [UnmanagedFunctionPointer(CallingConvention.Winapi)]
    private delegate uint CmNotifyCallback(nint hNotify, nint context, int action, nint eventData, uint eventDataSize);

    [DllImport("cfgmgr32.dll", ExactSpelling = true)]
    private static extern uint CM_Register_Notification(
        ref CmNotifyFilterDeviceInterface pFilter,
        nint pContext,
        CmNotifyCallback pCallback,
        out nint pNotifyContext);

    [DllImport("cfgmgr32.dll", ExactSpelling = true)]
    private static extern uint CM_Unregister_Notification(nint notifyContext);

    private readonly Action _onChanged;
    private readonly CmNotifyCallback _callbackDelegate;
    private readonly List<nint> _handles = new();
    private int _disposed;

    public bool IsActive => _handles.Count > 0 && Volatile.Read(ref _disposed) == 0;

    public NativeUsbHotplugWatcher(Action onChanged)
    {
        _onChanged = onChanged ?? throw new ArgumentNullException(nameof(onChanged));
        _callbackDelegate = HandleNotification;

        TryRegister(NativeSetupApi.GuidDevInterfaceUsbDevice);
        TryRegister(NativeSetupApi.GuidDevInterfaceUsbHub);
    }

    private void TryRegister(Guid interfaceGuid)
    {
        try
        {
            var filter = new CmNotifyFilterDeviceInterface
            {
                cbSize = (uint)Marshal.SizeOf<CmNotifyFilterDeviceInterface>(),
                Flags = CmNotifyFilterFlagAllInterfaceClasses,
                FilterType = CmNotifyFilterTypeDeviceInterface,
                ClassGuid = interfaceGuid
            };

            if (CM_Register_Notification(ref filter, nint.Zero, _callbackDelegate, out nint handle) == NativeCfgMgrAndUsbApi.CrSuccess &&
                handle != nint.Zero)
            {
                _handles.Add(handle);
            }
        }
        catch
        {
            // Graceful fallback when running on older/restricted environments
        }
    }

    private uint HandleNotification(nint hNotify, nint context, int action, nint eventData, uint eventDataSize)
    {
        if (Volatile.Read(ref _disposed) != 0) return 0;
        if (action is CmNotifyActionDeviceInterfaceArrival or CmNotifyActionDeviceInterfaceRemoval)
        {
            try { _onChanged(); } catch { /* Never throw across native callback boundary */ }
        }
        return 0;
    }

    public void Dispose()
    {
        if (Interlocked.Exchange(ref _disposed, 1) != 0) return;
        foreach (var h in _handles)
        {
            try { _ = CM_Unregister_Notification(h); } catch { }
        }
        _handles.Clear();
    }
}
