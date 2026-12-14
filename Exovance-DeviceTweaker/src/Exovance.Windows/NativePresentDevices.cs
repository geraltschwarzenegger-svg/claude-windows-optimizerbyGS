using System.Runtime.InteropServices;

namespace Exovance.Windows;

public static partial class NativeCfgMgrAndUsbApi
{
    [LibraryImport("cfgmgr32.dll", StringMarshalling = StringMarshalling.Utf16)]
    private static partial uint CM_Get_Device_ID_List_SizeW(out uint count, string filter, uint flags);

    [LibraryImport("cfgmgr32.dll", StringMarshalling = StringMarshalling.Utf16)]
    private static unsafe partial uint CM_Get_Device_ID_ListW(string filter, char* buffer, uint count, uint flags);

    private static readonly DevPropKey Manufacturer =
        new() { FmtId = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Pid = 13 };

    public sealed record PresentDevice(string Id, string Name, string Class, string Service, string Manufacturer);

    // Query only present devnodes. An id list is a MULTI_SZ with character count, not byte count.
    // Retry if hotplug changed its size between the two calls.
    public static unsafe IReadOnlyList<PresentDevice> EnumeratePresentDevices(string enumerator)
    {
        const uint flags = 0x101; // CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT
        for (int attempt = 0; attempt < 3; attempt++)
        {
            if (CM_Get_Device_ID_List_SizeW(out var count, enumerator, flags) != CrSuccess ||
                count is < 2 or > 4194304) break;

            var buffer = new char[count];
            fixed (char* ptr = buffer)
            {
                var status = CM_Get_Device_ID_ListW(enumerator, ptr, count, flags);
                if (status == CrBufferSmall) continue;
                if (status != CrSuccess) break;
            }

            var devices = new List<PresentDevice>();
            foreach (var id in new string(buffer).Split('\0', StringSplitOptions.RemoveEmptyEntries))
            {
                if (CM_Locate_DevNodeW(out uint node, id, CmLocateDevnodeNormal) != CrSuccess) continue;
                string Get(DevPropKey property) => TryGetDevNodeStringPropertyByHandle(node, in property) ?? string.Empty;
                string name = TryGetDevNodeStringPropertyByHandle(node, in DevPkeyFriendlyName)
                              ?? TryGetDevNodeStringPropertyByHandle(node, in DevPkeyDeviceDesc) ?? id;
                devices.Add(new PresentDevice(id, name, Get(DevPkeyClass), Get(DevPkeyService), Get(Manufacturer)));
            }

            return devices;
        }
        return [];
    }
}
