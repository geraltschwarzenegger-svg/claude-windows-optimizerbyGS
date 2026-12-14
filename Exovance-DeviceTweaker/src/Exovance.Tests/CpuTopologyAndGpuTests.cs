using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Xunit;

namespace Exovance.Tests;

public sealed class CpuTopologyAndGpuTests
{
    [Fact]
    public void IntelArrowLake_DetectsLpECores_AndNeverTriggersAmdDualCcd()
    {
        var raw = new List<RawLogicalCpuDescriptor>();
        // 8 P-cores (eff=1, L3 domain 0 = 36MB) + 12 Ring-E (eff=0, L3 domain 0) + 2 LP-E (eff=0, no L3 = -1)
        int idx = 0;
        for (int p = 0; p < 8; p++) raw.Add(new RawLogicalCpuDescriptor(0, idx++, p, 1, 0, 36L * 1024 * 1024, 0));
        for (int e = 0; e < 12; e++) raw.Add(new RawLogicalCpuDescriptor(0, idx++, 8 + e, 0, 0, 36L * 1024 * 1024, 0));
        for (int lp = 0; lp < 2; lp++) raw.Add(new RawLogicalCpuDescriptor(0, idx++, 20 + lp, 0, -1, 0, 0));

        var topo = CpuTopologyBuilder.Build(CpuVendor.Intel, "Intel Core Ultra 9 285K", raw, null, "Synthetic");

        Assert.True(topo.IsHybrid);
        Assert.True(topo.HasLowPowerECores);
        Assert.False(topo.IsDualCcd);
        Assert.False(topo.IsMultiCcd);
        Assert.Equal(8, topo.LogicalCpus.Count(c => c.Tier == CoreTier.Performance));
        Assert.Equal(12, topo.LogicalCpus.Count(c => c.Tier == CoreTier.EfficiencyRing));
        Assert.Equal(2, topo.LogicalCpus.Count(c => c.Tier == CoreTier.EfficiencyLowPower));
    }

    [Fact]
    public void AmdMultiCcd_4Ccds_PreservesAllFourDistinctDomainsWithoutSummingL3()
    {
        var raw = new List<RawLogicalCpuDescriptor>();
        int idx = 0;
        for (int ccd = 0; ccd < 4; ccd++)
        {
            long l3 = ccd == 0 ? 96L * 1024 * 1024 : 32L * 1024 * 1024;
            for (int core = 0; core < 4; core++)
            {
                int phys = (ccd * 4) + core;
                raw.Add(new RawLogicalCpuDescriptor(0, idx++, phys, 0, ccd, l3, 0));
                raw.Add(new RawLogicalCpuDescriptor(0, idx++, phys, 0, ccd, l3, 0));
            }
        }

        var topo = CpuTopologyBuilder.Build(CpuVendor.Amd, "AMD Ryzen Threadripper Synthetic", raw, null, "Synthetic");
        Assert.True(topo.IsMultiCcd);
        Assert.Equal(4, topo.CcdDomains.Count);
        Assert.True(topo.CcdDomains[0].IsVCache);
        Assert.True(topo.CcdDomains[0].IsPreferredGamingCcd);
        Assert.False(topo.CcdDomains[1].IsVCache);
        Assert.Equal(32L * 1024 * 1024, topo.CcdDomains[1].L3CacheBytes);
    }

    [Fact]
    public void MultiGroup96Threads_ExposesGroup0SafelyInsteadOfThrowing()
    {
        var raw = new List<RawLogicalCpuDescriptor>();
        for (int i = 0; i < 48; i++)
        {
            raw.Add(new RawLogicalCpuDescriptor(0, i, i / 2, 0, i / 16, 32L * 1024 * 1024, 0));
            raw.Add(new RawLogicalCpuDescriptor(1, i, i / 2, 0, 3 + (i / 16), 32L * 1024 * 1024, 1));
        }

        var topo = CpuTopologyBuilder.Build(CpuVendor.Amd, "AMD EPYC 96T", raw, null, "Synthetic");
        Assert.True(topo.IsMultiGroup);
        Assert.Equal(2, topo.ProcessorGroupCount);
        Assert.Equal(48, topo.Group0LogicalCount);
        Assert.Equal(96, topo.TotalLogicalCount);
    }

    [Fact]
    public void CppcEventParser_ParsesNamedXmlAttributesInAnyOrder()
    {
        string xml = """
            <Event>
              <EventData>
                <Data Name="HighestPerformance">210</Data>
                <Data Name="Number">4</Data>
                <Data Name="Group">0</Data>
                <Data Name="NominalPerformance">175</Data>
              </EventData>
            </Event>
            """;

        var map = CppcEventParser.ParseEventXmlRecords([xml]);
        Assert.True(map.TryGetValue((0, 4), out var rec));
        Assert.Equal(210, rec.HighestPerformance);
        Assert.Equal(175, rec.NominalPerformance);
    }

    [Fact]
    public void GpuClassifier_CorrectlyDistinguishesIntelArcIgpuAmdApuAndDiscrete()
    {
        Assert.Equal(GpuClass.Integrated, GpuClassifier.Classify(@"PCI\VEN_8086&DEV_7D55\3&11583659&0&10", "Intel(R) Arc(TM) Graphics", 0x8086, new PciLocationInfo(0, 0, 2, 0)));
        Assert.Equal(GpuClass.Integrated, GpuClassifier.Classify(@"PCI\VEN_8086&DEV_64A0\3&11583659&0&10", "Intel(R) Arc(TM) 140V GPU", 0x8086, new PciLocationInfo(0, 0, 2, 0)));
        Assert.Equal(GpuClass.Discrete, GpuClassifier.Classify(@"PCI\VEN_8086&DEV_56A0\4&1111&0&0008", "Intel(R) Arc(TM) A770 Graphics", 0x8086, new PciLocationInfo(0, 3, 0, 0)));
        Assert.Equal(GpuClass.Integrated, GpuClassifier.Classify(@"PCI\VEN_1002&DEV_15BF\4&2222&0&0041", "AMD Radeon 780M Graphics", 0x1002));
        Assert.Equal(GpuClass.Discrete, GpuClassifier.Classify(@"PCI\VEN_10DE&DEV_2882\4&3333&0&0008", "NVIDIA GeForce RTX 4060", 0x10DE));
        Assert.Equal(GpuClass.Virtual, GpuClassifier.Classify(@"ROOT\DISPLAY\0000", "Parsec Virtual Display Adapter", 0x0000));
    }
}
