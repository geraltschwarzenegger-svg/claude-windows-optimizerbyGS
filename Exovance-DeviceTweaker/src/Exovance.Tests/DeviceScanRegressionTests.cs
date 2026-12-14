using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.Irq;
using Exovance.Diagnostics.Network;
using Exovance.Diagnostics.RawInput;
using Exovance.Diagnostics.Xhci;
using Exovance.Windows;
using Xunit;

namespace Exovance.Tests;

public sealed class DeviceScanRegressionTests
{
    [Theory]
    [InlineData(null, MsiCapability.None, false)]
    [InlineData(1, MsiCapability.None, true)]
    [InlineData(2, MsiCapability.Msi, false)]
    [InlineData(3, MsiCapability.Msi, true)]
    [InlineData(4, MsiCapability.MsiX, false)]
    [InlineData(7, MsiCapability.MsiX, true)]
    [InlineData(15, MsiCapability.None, false)]
    public void InterruptSupport_ComesFromPciMask(int? mask, MsiCapability expected, bool line)
    {
        var caps = NativeCfgMgrAndUsbApi.DecodeInterruptCapabilities((uint?)mask, 8);
        Assert.Equal(expected, caps.Capability);
        Assert.Equal(line, caps.SupportsIntx);
        Assert.Equal(expected == MsiCapability.None ? null : 8, caps.Maximum);
    }

    private static byte[] Interrupt(ushort countOrGroup, int vector)
    {
        byte[] bytes = new byte[40];
        bytes[0] = bytes[16] = 1;
        bytes[20] = bytes[22] = 2;
        BitConverter.GetBytes(countOrGroup).CopyTo(bytes, 26);
        BitConverter.GetBytes(vector).CopyTo(bytes, 28);
        return bytes;
    }

    [Fact]
    public void LiveIrq_DoesNotInterpretTranslatedGroupAsCountOrInventVectors()
    {
        var translated = Interrupt(3, 60);
        var actual = LiveIrqResourceParser.ParseResourcePair(Interrupt(1, -3), translated);
        Assert.Equal(60, Assert.Single(actual.Vectors));
        Assert.False(LiveIrqResourceParser.ParseResourcePair(null, translated).IsStarted);

        var multi = LiveIrqResourceParser.ParseResourcePair(Interrupt(4, -3), translated);
        Assert.Equal(4, multi.Vectors.Count);
        Assert.All(multi.Vectors, id => Assert.Equal(-3, id));
    }

    [Fact]
    public void LiveIrq_RejectsPartialOrConflictingResourceSnapshots()
    {
        var raw = Interrupt(1, -5);
        var translated = Interrupt(0, 40);
        translated[22] = 0;
        Assert.False(LiveIrqResourceParser.ParseResourcePair(raw, translated).IsStarted);
        Assert.False(LiveIrqResourceParser.ParseCmResourceList(Interrupt(3, -5)).IsStarted);
        raw[16] = 2;
        Assert.False(LiveIrqResourceParser.ParseCmResourceList(raw).IsStarted);
        Assert.Empty(LiveIrqResourceParser.ParseResourcePair(raw, null).Vectors);
    }

    [Fact]
    public void UsbPort_DuplicateVidPidNeedsAnUnambiguousDriverKey()
    {
        var first = new WindowsXhciTopologyProvider.HubPortIoctlInfo(1, 0x1532, 0x1234, false,
            UsbNegotiatedSpeed.HighSpeed480Mbps, UsbNegotiatedSpeed.HighSpeed480Mbps,
            false, "A", null, 8000);
        var second = first with { PortNumber = 2, DriverKeyName = "B" };
        Assert.Same(second, WindowsXhciTopologyProvider.MatchPort([first, second], "b", 0x1532, 0x1234));
        Assert.Null(WindowsXhciTopologyProvider.MatchPort([first, second], null, 0x1532, 0x1234));
        Assert.Null(WindowsXhciTopologyProvider.MatchPort([first, first], "A", 0x1532, 0x1234));
        Assert.Null(WindowsXhciTopologyProvider.MatchPort([first], "A", 0x1532, 0x0010));
    }

    [Fact]
    public void MouseBinding_ArbitraryPciParentIsNotVerifiedXhci()
    {
        var result = RawInputDeviceBinder.ResolveToXhci(
            @"\\?\HID#VID_1234&PID_BBBB#00#{abcdef}",
            pnp => [pnp, @"PCI\VEN_8086&DEV_0000\0"],
            new HashSet<string>(StringComparer.OrdinalIgnoreCase));
        Assert.False(result.IsVerified);
        Assert.Null(result.BoundXhciInstanceId);
    }

    [Fact]
    public void Polling_ExcludesInitialBatchAndClearsIdleTier()
    {
        var rates = new RawInputRateEstimator();
        rates.RecordBatch(1, 64, DateTimeOffset.UtcNow);
        rates.RecordBatch(1.125, 125, DateTimeOffset.UtcNow);
        Assert.Equal(1000d, rates.ComputeStats(1.125).EffectiveHz);
        Assert.Equal(0d, rates.ComputeStats(3).EffectiveHz);
        Assert.Equal(PollingRateTier.Idle, rates.StableTier);
    }

    [Fact]
    public void Rss_ValidNonDefaultProfilesAloneAreNotDrift()
    {
        var reg = new RssState(true, 2, 4, 6, 2, 2);
        Assert.False(NetworkDriverClassifier.DetectRssDrift(reg, reg, true).HasDrift);
        Assert.True(NetworkDriverClassifier.DetectRssDrift(reg with { Profile = 6 }, null, true).HasDrift);
    }

    [Fact]
    public void Hub_DoesNotInheritDownstreamMicrophoneIdentity()
    {
        var resolved = UsbCompositeDeviceResolver.Resolve("Generic USB Hub", null, null, "USBHUB3", null,
            [new NativeCfgMgrAndUsbApi.DevNodeDescendantInfo("USB\\MIC", "USB microphone", "Microphone",
                null, "AudioEndpoint", "usbaudio")]);
        Assert.Equal(UsbDeviceRole.Hub, resolved.Role);
        Assert.Equal("USB Hub", resolved.DisplayName);
    }

    [Fact]
    public void AmdGpu_DoesNotInferDiscreteFromVendorAlone()
    {
        const string id = @"PCI\VEN_1002&DEV_0000\1";
        Assert.Equal(GpuClass.Unknown, GpuClassifier.Classify(id, "AMD Graphics Device", 0x1002));
        Assert.Equal(GpuClass.Discrete, GpuClassifier.Classify(id, "AMD Radeon RX 7900 XTX", 0x1002));
    }
}
