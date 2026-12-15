using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;
using Exovance.Core;

namespace Exovance.Windows;

public sealed record DriverSignatureVerification(
    DriverSignatureStatus Status,
    string? SignerName,
    string Source,
    int? Win32ErrorCode = null);

/// <summary>
/// Pure user-mode Authenticode embedded + Windows Driver Catalog (.cat) signature verifier via wintrust.dll.
/// Never guesses driver tampering; reports exact verification path and limits.
/// </summary>
public static partial class NativeDriverSignatureApi
{
    private static readonly Guid WintrustActionGenericVerifyV2 = new("00AAC56B-CD44-11d0-8CC2-00C04FC295EE");
    private static readonly Guid DriverActionVerify = new("F750E6C3-38EE-11d1-85E5-00C04FC295EE");

    private const uint WtdUiNone = 2;
    private const uint WtdRevokeNone = 0;
    private const uint WtdChoiceFile = 1;
    private const uint WtdChoiceCatalog = 2;
    private const uint WtdStateActionVerify = 1;
    private const uint WtdStateActionClose = 2;
    private const uint WtdCacheOnlyUrlRetrieval = 0x00001000;
    private const uint WtdDisableMd2AndMd4 = 0x00002000;
    private const int TrustENoSignature = unchecked((int)0x800B0100);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct WinTrustFileInfo
    {
        public uint cbStruct;
        public nint pcwszFilePath;
        public nint hFile;
        public nint pgKnownSubject;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct WinTrustCatalogInfo
    {
        public uint cbStruct;
        public uint dwCatalogVersion;
        public nint pcwszCatalogFilePath;
        public nint pcwszMemberTag;
        public nint pcwszMemberFilePath;
        public nint hMemberFile;
        public nint pbCalculatedFileHash;
        public uint cbCalculatedFileHash;
        public nint pcCatalogContext;
        public nint hCatAdmin;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct WinTrustData
    {
        public uint cbStruct;
        public nint pPolicyCallbackData;
        public nint pSIPClientData;
        public uint dwUIChoice;
        public uint fdwRevocationChecks;
        public uint dwUnionChoice;
        public nint pFileOrCatalog;
        public uint dwStateAction;
        public nint hWVTStateData;
        public nint pwszURLReference;
        public uint dwProvFlags;
        public uint dwUIContext;
        public nint pSignatureSettings;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct CatalogInfo
    {
        public uint cbStruct;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)]
        public string wszCatalogFile;
    }

    [DllImport("wintrust.dll", ExactSpelling = true, SetLastError = true)]
    private static extern int WinVerifyTrust(nint hwnd, ref Guid pgActionID, ref WinTrustData pWVTData);

    [DllImport("wintrust.dll", ExactSpelling = true, SetLastError = true, CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool CryptCATAdminAcquireContext2(
        out nint phCatAdmin,
        in Guid pgSubsystem,
        string? pwszHashAlgorithm,
        nint pStrongHashPolicy,
        uint dwFlags);

    [DllImport("wintrust.dll", ExactSpelling = true, SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool CryptCATAdminReleaseContext(nint hCatAdmin, uint dwFlags);

    [DllImport("wintrust.dll", ExactSpelling = true, SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool CryptCATAdminCalcHashFromFileHandle2(
        nint hCatAdmin,
        nint hFile,
        ref uint pcbHash,
        byte[]? pbHash,
        uint dwFlags);

    [DllImport("wintrust.dll", ExactSpelling = true, SetLastError = true)]
    private static extern nint CryptCATAdminEnumCatalogFromHash(
        nint hCatAdmin,
        byte[] pbHash,
        uint cbHash,
        uint dwFlags,
        ref nint phPrevCatInfo);

    [DllImport("wintrust.dll", ExactSpelling = true, SetLastError = true, CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool CryptCATCatalogInfoFromContext(
        nint hCatInfo,
        ref CatalogInfo psCatInfo,
        uint dwFlags);

    [DllImport("wintrust.dll", ExactSpelling = true, SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool CryptCATAdminReleaseCatalogContext(nint hCatAdmin, nint hCatInfo, uint dwFlags);

    public static DriverSignatureVerification VerifyFile(string? sysFilePath)
    {
        if (string.IsNullOrWhiteSpace(sysFilePath) || !Path.IsPathFullyQualified(sysFilePath))
        {
            return new DriverSignatureVerification(DriverSignatureStatus.FileMissing, null, "SYS path unresolved");
        }

        if (!File.Exists(sysFilePath))
        {
            return new DriverSignatureVerification(DriverSignatureStatus.FileMissing, null, $"SYS file not found ({Path.GetFileName(sysFilePath)})");
        }

        try
        {
            // 1. Check embedded Authenticode signature first (offline cache-only, never hits network)
            int embeddedStatus = VerifyEmbedded(sysFilePath);
            if (embeddedStatus == 0)
            {
                string? signer = TryReadCertificateSigner(sysFilePath);
                return new DriverSignatureVerification(DriverSignatureStatus.ValidEmbedded, signer, "WinVerifyTrust (Embedded Authenticode)");
            }

            // 2. Check Windows Driver Catalog (.cat) signature — standard for inbox/WHQL drivers
            var catResult = TryVerifyViaCatalog(sysFilePath);
            if (catResult is not null)
            {
                return catResult;
            }

            if (embeddedStatus == TrustENoSignature)
            {
                return new DriverSignatureVerification(DriverSignatureStatus.Unavailable, null, "WinVerifyTrust (no embedded signature, catalog verification inconclusive)", embeddedStatus);
            }

            return new DriverSignatureVerification(DriverSignatureStatus.InvalidOrUntrusted, TryReadCertificateSigner(sysFilePath), $"WinVerifyTrust (0x{embeddedStatus:X8})", embeddedStatus);
        }
        catch (Exception ex) when (ex is UnauthorizedAccessException or IOException)
        {
            return new DriverSignatureVerification(DriverSignatureStatus.Unavailable, null, $"File access denied ({ex.GetType().Name})");
        }
        catch (Exception ex)
        {
            return new DriverSignatureVerification(DriverSignatureStatus.Unavailable, null, $"WinVerifyTrust unavailable ({ex.GetType().Name})");
        }
    }

    private static int VerifyEmbedded(string filePath)
    {
        nint pathPtr = Marshal.StringToCoTaskMemUni(filePath);
        nint fileInfoPtr = nint.Zero;
        try
        {
            var fileInfo = new WinTrustFileInfo
            {
                cbStruct = (uint)Marshal.SizeOf<WinTrustFileInfo>(),
                pcwszFilePath = pathPtr
            };
            fileInfoPtr = Marshal.AllocCoTaskMem(Marshal.SizeOf<WinTrustFileInfo>());
            Marshal.StructureToPtr(fileInfo, fileInfoPtr, false);

            var data = new WinTrustData
            {
                cbStruct = (uint)Marshal.SizeOf<WinTrustData>(),
                dwUIChoice = WtdUiNone,
                fdwRevocationChecks = WtdRevokeNone,
                dwUnionChoice = WtdChoiceFile,
                pFileOrCatalog = fileInfoPtr,
                dwStateAction = WtdStateActionVerify,
                dwProvFlags = WtdCacheOnlyUrlRetrieval | WtdDisableMd2AndMd4
            };

            var action = WintrustActionGenericVerifyV2;
            int status = WinVerifyTrust(nint.Zero, ref action, ref data);
            data.dwStateAction = WtdStateActionClose;
            _ = WinVerifyTrust(nint.Zero, ref action, ref data);
            return status;
        }
        finally
        {
            if (fileInfoPtr != nint.Zero) Marshal.FreeCoTaskMem(fileInfoPtr);
            Marshal.FreeCoTaskMem(pathPtr);
        }
    }

    private static DriverSignatureVerification? TryVerifyViaCatalog(string filePath)
    {
        // Try SHA256 first (modern Win10/11 WHQL catalogs), fall back to SHA1
        foreach (var hashAlg in new[] { "SHA256", "SHA1" })
        {
            if (!CryptCATAdminAcquireContext2(out nint hCatAdmin, in DriverActionVerify, hashAlg, nint.Zero, 0) || hCatAdmin == nint.Zero)
            {
                continue;
            }

            try
            {
                using var fs = new FileStream(filePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
                uint hashSize = 0;
                nint fileHandle = fs.SafeFileHandle.DangerousGetHandle();
                _ = CryptCATAdminCalcHashFromFileHandle2(hCatAdmin, fileHandle, ref hashSize, null, 0);
                if (hashSize == 0 || hashSize > 256) continue;

                var hash = new byte[hashSize];
                if (!CryptCATAdminCalcHashFromFileHandle2(hCatAdmin, fileHandle, ref hashSize, hash, 0))
                {
                    continue;
                }

                nint prev = nint.Zero;
                nint catInfoHandle = CryptCATAdminEnumCatalogFromHash(hCatAdmin, hash, hashSize, 0, ref prev);
                if (catInfoHandle == nint.Zero)
                {
                    continue;
                }

                try
                {
                    var catInfo = new CatalogInfo { cbStruct = (uint)Marshal.SizeOf<CatalogInfo>() };
                    if (!CryptCATCatalogInfoFromContext(catInfoHandle, ref catInfo, 0) || string.IsNullOrWhiteSpace(catInfo.wszCatalogFile))
                    {
                        continue;
                    }

                    string memberTag = Convert.ToHexString(hash);
                    int catStatus = VerifyCatalogMember(hCatAdmin, catInfo.wszCatalogFile, filePath, memberTag, hash);
                    string catFileName = Path.GetFileName(catInfo.wszCatalogFile);
                    string? signer = TryReadCertificateSigner(catInfo.wszCatalogFile);

                    if (catStatus == 0)
                    {
                        return new DriverSignatureVerification(
                            DriverSignatureStatus.ValidCatalog,
                            signer,
                            $"WinVerifyTrust (Catalog {catFileName}, {hashAlg})");
                    }

                    return new DriverSignatureVerification(
                        DriverSignatureStatus.InvalidOrUntrusted,
                        signer,
                        $"WinVerifyTrust (Catalog {catFileName} failed: 0x{catStatus:X8})",
                        catStatus);
                }
                finally
                {
                    CryptCATAdminReleaseCatalogContext(hCatAdmin, catInfoHandle, 0);
                }
            }
            finally
            {
                CryptCATAdminReleaseContext(hCatAdmin, 0);
            }
        }

        return null;
    }

    private static int VerifyCatalogMember(nint hCatAdmin, string catalogPath, string memberPath, string memberTag, byte[] hash)
    {
        nint catPathPtr = Marshal.StringToCoTaskMemUni(catalogPath);
        nint memPathPtr = Marshal.StringToCoTaskMemUni(memberPath);
        nint tagPtr = Marshal.StringToCoTaskMemUni(memberTag);
        nint hashPtr = Marshal.AllocCoTaskMem(hash.Length);
        nint catInfoPtr = nint.Zero;
        try
        {
            Marshal.Copy(hash, 0, hashPtr, hash.Length);
            var wtc = new WinTrustCatalogInfo
            {
                cbStruct = (uint)Marshal.SizeOf<WinTrustCatalogInfo>(),
                dwCatalogVersion = 0,
                pcwszCatalogFilePath = catPathPtr,
                pcwszMemberTag = tagPtr,
                pcwszMemberFilePath = memPathPtr,
                pbCalculatedFileHash = hashPtr,
                cbCalculatedFileHash = (uint)hash.Length,
                hCatAdmin = hCatAdmin
            };
            catInfoPtr = Marshal.AllocCoTaskMem(Marshal.SizeOf<WinTrustCatalogInfo>());
            Marshal.StructureToPtr(wtc, catInfoPtr, false);

            var data = new WinTrustData
            {
                cbStruct = (uint)Marshal.SizeOf<WinTrustData>(),
                dwUIChoice = WtdUiNone,
                fdwRevocationChecks = WtdRevokeNone,
                dwUnionChoice = WtdChoiceCatalog,
                pFileOrCatalog = catInfoPtr,
                dwStateAction = WtdStateActionVerify,
                dwProvFlags = WtdCacheOnlyUrlRetrieval | WtdDisableMd2AndMd4
            };

            var action = DriverActionVerify;
            int status = WinVerifyTrust(nint.Zero, ref action, ref data);
            data.dwStateAction = WtdStateActionClose;
            _ = WinVerifyTrust(nint.Zero, ref action, ref data);
            return status;
        }
        finally
        {
            if (catInfoPtr != nint.Zero) Marshal.FreeCoTaskMem(catInfoPtr);
            Marshal.FreeCoTaskMem(hashPtr);
            Marshal.FreeCoTaskMem(tagPtr);
            Marshal.FreeCoTaskMem(memPathPtr);
            Marshal.FreeCoTaskMem(catPathPtr);
        }
    }

    private static string? TryReadCertificateSigner(string filePath)
    {
        try
        {
            if (X509Certificate2.GetCertContentType(filePath) == X509ContentType.Authenticode)
            {
                using var cert = X509CertificateLoader.LoadCertificateFromFile(filePath);
                return cert.GetNameInfo(X509NameType.SimpleName, forIssuer: false);
            }
        }
        catch
        {
            // Fall back to null signer when cert cannot be parsed directly
        }

        return null;
    }
}
