using System.Text;
using Exovance.Core;
using Exovance.Diagnostics.Network;
using Exovance.Diagnostics.RawInput;
using Xunit;

namespace Exovance.Tests;

public sealed class RawInputAndNetworkDriverTests
{
    [Fact]
    public void RawInputRateEstimator_AccuratelyMeasures8000HzBatchedDeliveries()
    {
        var est = new RawInputRateEstimator();
        var utc = DateTimeOffset.UtcNow;

        // Simulate 8000 Hz mouse delivered in 4-packet GetRawInputBuffer batches every 0.5 ms (2000 batches/sec * 4 = 8000 Hz)
        double t = 10.0;
        for (int i = 0; i < 1200; i++)
        {
            est.RecordBatch(t, validPacketCount: 4, utc);
            t += 0.0005;
        }
        est.RecordZeroDeltaFiltered(15);

        var (hz, median, p95, p99, jitter) = est.ComputeStats(t);
        Assert.InRange(hz, 7600.0, 8400.0);
        Assert.InRange(median, 0.11, 0.14); // 1000ms / 8000Hz = 0.125ms
        Assert.Equal(PollingRateTier.Hz8000, est.StableTier);
        Assert.Equal(15, est.ZeroDeltaFilteredCount);
        Assert.True(jitter < 0.05);
        Assert.True(p99 >= p95);
    }

    [Fact]
    public void RawInputDeviceBinder_ResolvesHidMouseToExactXhciController()
    {
        var xhciId = @"PCI\VEN_8086&DEV_06ED&SUBSYS_50071458&REV_00\3&11583659&0&A0";
        var known = new HashSet<string>(StringComparer.OrdinalIgnoreCase) { xhciId };

        IReadOnlyList<string> FakeWalker(string pnp) =>
        [
            pnp,
            @"USB\VID_1532&PID_00B7&MI_00\6&AABBCC&0&0000",
            @"USB\VID_1532&PID_00B7\5&112233&0&3",
            @"USB\ROOT_HUB30\4&998877&0&0",
            xhciId
        ];

        var (pnpId, boundXhci, verified) = RawInputDeviceBinder.ResolveToXhci(
            @"\\?\HID#VID_1532&PID_00B7&MI_00#7&123456&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}",
            FakeWalker,
            known);

        Assert.True(verified);
        Assert.Equal(xhciId, boundXhci);
        Assert.Equal(@"HID\VID_1532&PID_00B7&MI_00\7&123456&0&0000", pnpId);
    }

    [Fact]
    public void PeImportInspector_DetectsNetAdapterCxImportInSyntheticPe32PlusDriver()
    {
        byte[] pe = BuildMinimalPe32PlusWithImports(["ntoskrnl.exe", "netadaptercx.sys"]);
        var imports = PeImportInspector.ReadImportedDllNames(pe);

        Assert.Contains("netadaptercx.sys", imports, StringComparer.OrdinalIgnoreCase);
        var (model, _) = NetworkDriverClassifier.ClassifyDriverModel(isVirtual: false, imports);
        Assert.Equal(NetworkDriverModel.NetAdapterCx, model);
    }

    [Fact]
    public void NetworkDriverClassifier_IsolatesWireGuardAndDetectsRssDrift()
    {
        var (isVirt, _) = NetworkDriverClassifier.DetectVirtualAdapter(@"SWD\WINTUN\{GUID}", "WINTUN", "WireGuard Tunnel");
        Assert.True(isVirt);

        var reg = new RssState(Enabled: true, Profile: null, BaseProcessor: 4, MaxProcessor: 6, NumQueues: 2, MaxProcessors: 2);
        var live = new RssState(Enabled: true, Profile: 3, BaseProcessor: 0, MaxProcessor: 15, NumQueues: 4, MaxProcessors: 4);

        var (hasDrift, details) = NetworkDriverClassifier.DetectRssDrift(reg, live, isHybridCpu: true);
        Assert.True(hasDrift);
        Assert.Contains(details, d => d.Contains("*RSSProfile", StringComparison.Ordinal));
        Assert.Contains(details, d => d.Contains("BaseProcessor drift", StringComparison.Ordinal));
    }

    private static byte[] BuildMinimalPe32PlusWithImports(string[] dllNames)
    {
        // Minimal valid PE32+ image with 1 section (.rdata at RVA 0x1000, RawPtr 0x200)
        var buf = new byte[0x600];
        buf[0] = (byte)'M'; buf[1] = (byte)'Z';
        BitConverter.GetBytes(0x80).CopyTo(buf, 0x3C); // e_lfanew = 0x80

        int pe = 0x80;
        buf[pe] = (byte)'P'; buf[pe + 1] = (byte)'E';
        BitConverter.GetBytes((ushort)1).CopyTo(buf, pe + 4 + 2);    // NumberOfSections = 1
        BitConverter.GetBytes((ushort)0xF0).CopyTo(buf, pe + 4 + 16); // SizeOfOptionalHeader = 0xF0

        int opt = pe + 24;
        BitConverter.GetBytes((ushort)0x20B).CopyTo(buf, opt); // PE32+ Magic
        // Import Directory = DataDirectory[1] at opt + 112 + 8
        BitConverter.GetBytes(0x1000u).CopyTo(buf, opt + 112 + 8);  // ImportRva
        BitConverter.GetBytes(0x100u).CopyTo(buf, opt + 112 + 12);  // ImportSize

        int sec = opt + 0xF0;
        BitConverter.GetBytes(0x400u).CopyTo(buf, sec + 8);  // VirtualSize
        BitConverter.GetBytes(0x1000u).CopyTo(buf, sec + 12); // VirtualAddress
        BitConverter.GetBytes(0x400u).CopyTo(buf, sec + 16); // SizeOfRawData
        BitConverter.GetBytes(0x200u).CopyTo(buf, sec + 20); // PointerToRawData

        int descPos = 0x200;
        int strPos = 0x300;
        foreach (var dll in dllNames)
        {
            uint nameRva = (uint)(0x1000 + (strPos - 0x200));
            BitConverter.GetBytes(nameRva).CopyTo(buf, descPos + 12);
            BitConverter.GetBytes(0x1080u).CopyTo(buf, descPos + 16); // FirstThunk non-zero
            var ascii = Encoding.ASCII.GetBytes(dll + "\0");
            ascii.CopyTo(buf, strPos);
            strPos += ascii.Length;
            descPos += 20;
        }

        return buf;
    }
}
