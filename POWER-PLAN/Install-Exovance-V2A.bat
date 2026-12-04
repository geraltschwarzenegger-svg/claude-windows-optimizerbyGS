@echo off
setlocal EnableExtensions
title Install Exovance V3 04.12.2026 Power Plan

set "EXOVANCE_BAT=%~f0"
set "EXOVANCE_DIR=%~dp0"

net session >nul 2>&1
if errorlevel 1 (
    if /I "%~1"=="--elevated" (
        echo [ERROR] Administrator privileges are required.
        pause
        exit /b 1
    )
    echo Requesting Administrator rights via UAC...
    powershell -NoProfile -ExecutionPolicy Bypass -Command "try { Start-Process -FilePath 'cmd.exe' -ArgumentList '/c', ('\"\"' + $env:EXOVANCE_BAT + '\" --elevated\"') -Verb RunAs } catch { exit 1 }"
    if errorlevel 1 (
        echo [ERROR] Elevation cancelled. Right-click - Run as administrator.
        pause
        exit /b 1
    )
    exit /b 0
)

echo Activating Exovance V3 04.12.2026 (Made in Exovance)...
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
    "$ErrorActionPreference='Stop';" ^
    "$bat=$env:EXOVANCE_BAT; $dir=$env:EXOVANCE_DIR;" ^
    "$pow=$null;" ^
    "foreach($cand in @('Exovance-V3-04.12.2026.pow','EXOVANCE-V2A.pow')){ $p=Join-Path $dir $cand; if(Test-Path -LiteralPath $p){ $pow=$p; break } };" ^
    "$tmpPow=$null;" ^
    "if(-not $pow){" ^
    "  $b64=((Get-Content -LiteralPath $bat) | Where-Object { $_ -like '::POWDATA:*' } | ForEach-Object { $_.Substring(10) }) -join '';" ^
    "  if([string]::IsNullOrWhiteSpace($b64)){ throw 'Embedded power plan payload not found.' };" ^
    "  $gz=[Convert]::FromBase64String($b64);" ^
    "  $in=New-Object IO.MemoryStream(,$gz);" ^
    "  $ds=New-Object IO.Compression.GZipStream($in,[IO.Compression.CompressionMode]::Decompress);" ^
    "  $out=New-Object IO.MemoryStream;" ^
    "  $ds.CopyTo($out); $ds.Dispose(); $in.Dispose();" ^
    "  $tmpPow=Join-Path $env:TEMP 'Exovance-V3-04.12.2026.pow';" ^
    "  [IO.File]::WriteAllBytes($tmpPow,$out.ToArray()); $out.Dispose();" ^
    "  $pow=$tmpPow;" ^
    "};" ^
    "$act=(& powercfg.exe /getactivescheme | Out-String);" ^
    "if($act -notmatch '([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})'){ throw 'Cannot detect active power scheme' };" ^
    "$old=$matches[1];" ^
    "$bakDir=$dir; try { $t=Join-Path $bakDir '.writecheck'; [IO.File]::WriteAllText($t,'1'); Remove-Item $t -Force } catch { $bakDir=$env:TEMP };" ^
    "$bak=Join-Path $bakDir ('backup-before-exovance-v3-'+(Get-Date -Format 'yyyyMMdd-HHmmss')+'.pow');" ^
    "& powercfg.exe /export $bak $old | Out-Null; if($LASTEXITCODE -ne 0){ throw 'Backup export failed' };" ^
    "Write-Host ('[OK] Backup saved: ' + $bak) -ForegroundColor Green;" ^
    "$listBefore=(& powercfg.exe /list | Out-String);" ^
    "$prevIds=@();" ^
    "foreach($ln in ($listBefore -split '\r?\n')){ if($ln -like '*Exovance V3 04.12.2026*' -and $ln -match '([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})'){ $prevIds += $matches[1] } };" ^
    "$imp=(& powercfg.exe /import $pow | Out-String);" ^
    "if($LASTEXITCODE -ne 0 -or $imp -notmatch '([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})'){ throw ('Import failed: ' + $imp) };" ^
    "$guid=$matches[1];" ^
    "& powercfg.exe /changename $guid 'Exovance V3 04.12.2026' 'Made in Exovance' | Out-Null;" ^
    "& powercfg.exe /setactive $guid | Out-Null; if($LASTEXITCODE -ne 0){ throw 'SetActive failed' };" ^
    "foreach($pid0 in $prevIds){ if($pid0 -ne $guid){ & powercfg.exe /delete $pid0 | Out-Null } };" ^
    "if($tmpPow -and (Test-Path -LiteralPath $tmpPow)){ Remove-Item -LiteralPath $tmpPow -Force -ErrorAction SilentlyContinue };" ^
    "$ver=(& powercfg.exe /getactivescheme | Out-String);" ^
    "if($ver -notmatch [regex]::Escape($guid)){ throw ('Verify failed: ' + $ver) };" ^
    "Write-Host ('[OK] Exovance V3 04.12.2026 (Made in Exovance) ACTIVE: ' + $guid) -ForegroundColor Cyan;" ^
    "Write-Host ('Rollback: powercfg /setactive ' + $old)"

if errorlevel 1 (
    echo.
    echo [FAILED] Installation returned an error.
    pause
    exit /b 1
)

echo.
pause
exit /b 0
::POWDATA:H4sIAAAAAAAEAO2dS3BdxZmAD7YB8QrmLZ65IRBMQkO/HySACI8ICERAApfwiPuJDMYoQIx4JcrU
::POWDATA:LFhqVuOldqMlm6nS0otZaKklm6nS0kutprSZ8vx9W8bCV0J9NOfMVKrUZetc3Xt07v/93f33//fz
::POWDATA:o/huuqxpmvz/yv+Y+JfD//yfl+XXh5uS8utBfrFYXj/TzDcfNqcb25xqfBMb1LzW0ObJ5uFmDt7/
::POWDATA:tDlI/zjp3n//t//6/5bhIB2kg3SQDtJBOkgH6SAdpIN0kA7S/02adSdOjV4c/f77F/oCvj5//vyp
::POWDATA:9x/67vf8Gbx1/sat+9YWyu+H4PXkPzXNma3Pp7c+n4T/9269vg/+R2WJxyEiajFGPIqEDIZX+GIi
::POWDATA:+d4FeMbH75fn5f//mmVtch/EkYWbt56VE8/vHRq9vHwAPwaHxn8/BHeN3jp8c/NEc30z6uAo3Rnw
::POWDATA:3mR575K/KdyD73Hnz66+oKCrC+cFfVzKvT1lWQGLxsgV0HKCuBMBGacUEkwkZ7UjnNN877fwjNPv
::POWDATA:/6g5AirIvx/ZEvTJp16Nn3xy4tS7z50KcX73+56+5L4NuG8RPlgptDtyTV52UdbzWymrY/2yi/l5
::POWDATA:4fO7tr7rOy5HgzRBIUstcHHjkZEao2SIV1hQ4iW+lCtUcm2/byeuWRBy8VB7rpVDe3MJEqIVAiPn
::POWDATA:mIb88hwZQxyK1iemXBTR677ya+owlPXD7bkWD+/NJRXTkQJN1FYgbjlFjkiLIuY4KmmUkLEvrkn4
::POWDATA:cOpIe67ZI3tzaRwZFLUI+WU4cAUNryLYlcCIETF5KVlfXBvw4eTl7bmmLt+bK7AgQPyAPEkJccoj
::POWDATA:MsEzqGnERaUZw2SsfnXFtQrybeyDa/KKCi7JjCAaCp6QAXHGBdI2QWE0idHkqCTY9MW1BPKtXtGe
::POWDATA:a6OGyzqJmcyGPUXEk/NIUxERWMKAwVBSLmRfXPNXNs3Sle25Vq+s4HLeRAqmUIZoEDeRIUN9QNpT
::POWDATA:xw2Xjqve2q+ZiaaZn2jPtTSxN1fyiinqJLLQkEE5jBFpZRQiIhrNSaLe2764jl3VNDNXteeav6qG
::POWDATA:ywibOCCBWYf2CyqZZsIiqG2EEchNMJj53mV4xsl0dbNxWWnLVw+Vtm/pcGkr5o8U2zpzebFFx64o
::POWDATA:dbe5spT1b68sZeObiaLLr68q372b/3QBafmalv5TUMHZSMEEZvuOqUXgNoEbKZVSUXOtfbg0ny6r
::POWDATA:zKft9+2UT2vg621evXs+Da++KOv2fBpcs3c+MQzmPBqHXEzARYgBP4MSZLUgyRGacMou7kiOk+my
::POWDATA:Bl9T/qaP8rgCz16/ZnfOwbY82c45cW2FnxiVkS44RDCGQqkC1DgaBEoq0GAtwAryQ9+7VU2atZvb
::POWDATA:lRswWd4kqxG2Fr6XxFwPQNMGfDjKqdeJ9tZ+TlwH3Nftrs/Fa3fW5/C6vfVJLOMuOwIqSgfeAI3I
::POWDATA:moCRhKoewUPVUCf64loH+SZ+1J4L/2hvLipCsoQbJEKAeEIxiZywLrur4HYLp4lWfXGtgHzr++Ca
::POWDATA:uL6CyyTpwe4iLYNFXHuBTIJfE7Q9ypHEeeitnVkE+VauL7JcEuaX+P/o+Affj//r9LBeoQcFkZSl
::POWDATA:yaCgk4dyKw1yWDnEWHRKC2u97a0+ngHGs0fb5++5o3tzGW69DNQgxTz4fcRKpLFJSDLJnKUE/KPe
::POWDATA:4qq5G0C+G9pznb2hgisoTQTQqBihfTIK/CNISMCbWCRMmezNzkzf2DRzN7bnOnPj3lzWJU8FtLZM
::POWDATA:YojvPfgThkeLiCIOxyC4tK4vrsFNTTN9U3uuuZv25nKBOZXjKpx7YXgw0N6Ba4siCeCoW3D75Jif
::POWDATA:1BXXJsg3uLk91/TNFfEHB+vJvUZBeLAbLDDkNIsoeUEoEd5hPuL6ZuQnXdXMXlfayKkflTZl8vpi
::POWDATA:gwdHiw3aPFrq7NoNpYwv31jKxMJNRYfDm8t39uFPDm4B5lt219Pgopq+n/+3VLQzXAQtOEHM8NxL
::POWDATA:QCGkxlQgwqzSPEllnPqh773wrLXbW/pZFuIoDt9LDINyBw460kEp5KiLzlmGof3uq9zN3Qp6uXV3
::POWDATA:fW7esrM+z95a4bdqwazUBFEFhY+D9wp+a4JKRTFh0SioZr1xTd8GeX5be64zt+3NxTX4jQrsusBJ
::POWDATA:gJ+lKbIicCSYczphFSkd66forPxPQvmfbM81N1nBZbTHnFsE+QN+sWQQSgmoBMJD6YyBR6l667fd
::POWDATA:BPkGt7fnmr69xv5FoxPQiJT7lXwkEDHCr8QxDf+4xxf7y06mI83araXsLt9W8nphsuhmeHt51p71
::POWDATA:/+6W9T9KTAhUfcEE2Wp3IuaICmqkdDZg0ZufMHcH6O+OH9D77Tvr/ewdFfE5Aek92DUF+kc8Ymh3
::POWDATA:GI8oeqg34LxTonvz66bvhDJ/Z3uuM3fuzeWZTDg6yCAD3hy3CkN+xYiwhlbCU085682uDUCY6bva
::POWDATA:c83dVcHFqVPGWmQty3EWdxAX64SoT4xaa7Cl/dV/EGZwd3uu6bsr6r/ANIEPjkjwCsohNEFWiIAS
::POWDATA:hoA/CQ/VS1zgGtX/O0rZXb6z5PXCXUU3w7vLs3ar/xfmfc/9pF3951oqmphGyhrQuwOXU7ukEQNv
::POWDATA:xEViQuRj9eRIpd6337dj/b8H9HfPD+j97p31fvaeCn8qxwkc4lURLYXyhAk0/YQBl7MREyhlpjd/
::POWDATA:evrHkA8/LrIMd9B7F2kU/w+aVvH/bvo88+OK+J/5ECUPKCiKSzmxWmLklRA2RaVi6m0c4Qxwnh0U
::POWDATA:WdpwnRvUjGc5yw20DkzLlONJD3FXcOB3QOzPGNWBjurn+qh+Hm7W7illazAoOtkclGfs1S7P3t+y
::POWDATA:XiajSNQGxegC+OVCgL5DRCYKMxryZby3/rSJe8EHuXd3fS/+ZGd9D++tGJ/3VrM8ziYjB/9VmAR+
::POWDATA:uQKPT0lHAibesN7G2dZBvomftufCP60Yx2YQbjhJUUiWg/8asr0BOxqxiYwHTE3ojWsF5FvfB9fE
::POWDATA:fRX9SNIYcKQgeoLWB3IpemQoc0gmTrTiIZjYW3/LIgiwcl97rvUaLpMSyUNsAAN+r8cq98ODm+4Z
::POWDATA:xTIoTtx3fm9ul2fvLWV36qclryfvK7rZuK88qxd+sBkr9+/OP7iI/33++yvirWStU8RCbsYcR9Lc
::POWDATA:Xw9xCaVgagz4BIGYH/reC+OBKw+0s2sC2l4eoCHm1Kbcz2Fyf3oeNwOP3FOpY3/jOus/gzL/wO76
::POWDATA:nP3ZzvrED+ytzxgJTQZLFKgCPw+8O+TyiEEUyRIrlAxp1I5cGA+ceqD8zW76fXrr2QuupX65gFZL
::POWDATA:ZOvjIN7UlCMjfR6RcRI7xXHAvel36hjo8Nju+l19YGf9Lh6r6M+R3gaIfJDkMbeH2iJtqEI+Kgd6
::POWDATA:j46J3vy5yQebZurB9lyzD3bCNeZ/h0qu7fftOP8J5Jv8eXuuqZ9XcHkvnOQAQkLK/TkKuMDchOgZ
::POWDATA:2FiixXj/W1dcqyDfxj64Jn/RCVdv/SVLIN/qL9pzbVRwEWqxdZyjFKlG0DoY5Fj2PAE2cW4ktv3N
::POWDATA:f3qoaZYeas+1+lAnXGN+dFflcAY1zTxqz7WEKriS9clLiApG/fZuNC4NYbzAPHpslAOfrS+uYw83
::POWDATA:zczD7bnmH64ZB2GQXxCKWZHjTA7BO+QRQUkl8NQEYdyRS7m66t9uHmmaY4+055p5pIIrhCCs5khY
::POWDATA:Ba0xUxDKQdlEwWGnvdJasVbx8yj+zzm8S/zfpv59C/IPcHvuaVzRDyulVslEFFmetxxcQhDn+TxP
::POWDATA:zzFNvNT9ze9dA/k298E1IJ1w9dYOLIN8a6Q912YNVx6Q5Skg4nN/JVQ6ZB3xCFx2pjQxnruxeO9Q
::POWDATA:Jdf2+3biWoAasEzbc63RingHJxcTINFowPoHCpYTGmuEfQpaKO6sH2vfuuIaQglfYO25llknXGPt
::POWDATA:W1dcGEr4kLfnWuAVXBCSgkOlkLQauLzP4xw5mIk2KeyMjLS3cjgBkRoW7bmGohMufylXV+32Osg3
::POWDATA:IdtzYVnBJZzPA7goaCh9nEWKtMQCxYijl9FIJ8bWBXSVXysg3/o+uCZUBZcUkaS8nkiS3P/FLNhD
::POWDATA:oRHGgWClgudkbFyqK65FkG9Fteda74art3Ucs6CxRd2ea0VXcDmFIW7GyIdgEI9SImsp/IiaE2iw
::POWDATA:NVG9+RtToLFZ055r0XTC1Zu/MfkoxPyPtueafbSGy9CgoOAJC1aQa0GQ5XlQm4igtI2R9FcON0C+
::POWDATA:yV+255r6ZQ1XsIlHA44TZnk8QEFEkzCSVGNCiSQypku5vr6pjmv7fTv2f4B8G/vgmvxVBVegDhNB
::POWDATA:kQrCI260QxoaMMTyUjBmqKX+u/Hszvs/QL7VX7Xn2qjhipwL7BiSROX6ZQhyOhEknDOG6aSJHYs7
::POWDATA:u+Kafwxi/sfac60+VjHeFpSEPLEoanA1OKYQWYMrjygRmkPVE9qGvrhmHoeY//H2XEuPV6yHzX4v
::POWDATA:zQt7U7aHJi9BxGAUtVQ86GgSp731Lx57AmL+J9pzzT9RwUWkz+tqkDQiIi64QEbZAD+Cp4G4AP5V
::POWDATA:vncU/081VfF/V9wD+L7pqfbcc1OdcI+1A11xbYJ8gyfbc00/WcNlnBLgCGPMHNgVDeU0T9/kIVDj
::POWDATA:GcZGjdmVrrjWQL7NfXANft0J11h/VldcyyDf2q/bc23WcCmdFyU6RJzJ8/AJQTpZBeWQRfBLQkrj
::POWDATA:8y664lp4CmL+p9pzrT1VwWU4M45SRLPR5JqB5x8YR0k5Hz1EoDuMxzSVXNvv27H/42m46en2XMtP
::POWDATA:V3B5Cu2zA4cxcQ1cJCEIRGWOYwJVnFqLe5sPjZ+BmP+Z9lwLz1TMtyI4Lz4iyCtucr9OnjesOLIY
::POWDATA:J8YEtNvj/R9d5dfEsxDzP9uea/hsBZdw2EaWcylC/RJQtbTXBnkjCfEUgtL+xqfXQb6J37Tnwr/p
::POWDATA:hKs3/3EF5FvfB9fEdM26P0rBHubZ03n9TgDnWBOTkGaKQxjgoVCO9Vd1Vb8WQb6V6fZc6zVcgXJn
::POWDATA:IZew0znuxIDEsQezjxVnHudZ4n1xzT4HMf9z7blWnuuCa3xfn664pp4Hv/T59lyLz1dwJQrhipNI
::POWDATA:4jxfS0SBbBQCKcWS9hCL2jhWDo9Ucm2/b8f+jxcg5n+hPdfsC1VcSfhkUSKQS1xTqGlgLFA0zEYt
::POWDATA:Epeut3h6A+Sb/G17rqnfVsyHpBoisJjXTUua94nhyOCkkKAuQeipoH7ZS7m68qNWQb6NfXBNvljB
::POWDATA:ZViIMW9g4WLK+xKA52F8njwnAjbgi0jeW//9Esi3+mJ7ro1uuEJf5XD+JYj5X2rPtfpSBRcYQ261
::POWDATA:RYQDDed5ZlzM7j13wQVilGC9jY/N/A5i/t8VWWaabtMo/s8PbTH/f9f+lt9VzJdlTjsZPMIyr6cK
::POWDATA:xCOTV5ZjyXk0GHs9Pv/u8ko9br9vx/n/wHl2S4FtuM7N1Kz/Z1773K4kkyelUoVs0Arsr2UpRo91
::POWDATA:6G2+ydzLIN/L7bnOvlzDFZiVJK8aMBA/WJ/bS+pQ5EEnyTiTqjf/ZvqVppl7pT3XmVcquDT3CTwB
::POWDATA:xFyZL6mBMAEh1dIb5aBZGWtXuuIavNo006+255p7tROusXivK65NkG/w+/Zc07+v2NcAh2iTdEiY
::POWDATA:3P8swL/RlgvkrUocU84J6W3cag3k29wH1+APFVxUW6kpBHgCvBoORhBBvSKI4Eg5OG5ejM/n6iq/
::POWDATA:lkG+tT+059qs4ZLSWBENUo7kfZcYRdCCWsQNMdg6n6LrbR7owmtNs/xae6611yq4bMTa5f0AQu5f
::POWDATA:lrl+BQluAcsrZoWUgo/Vr678tuHrcNPr7bmWX6/g8gIznfI6ltzvYCRGJq87YMw6m4RhYjwu6ooL
::POWDATA:D5tmOGzPtTDshGvM3+hs/s8bTYPfaM81fKOCKzKm8n6MOGiIiwiXyGY4npjiJnCFx+drNZVc2+/b
::POWDATA:sf8L5Jv4Y3su/McKrmQwC4yhvFUm5FdgyEItQ1GKiBkVmMuxdnnqusNVXNvv27H/C+Rb3wfXxJs1
::POWDATA:69KFJp5B1GCsy+sVVZ6v5ZDxxud55TjK3uahLYJ8K2+251qv4VIuYqkMoppA+xWkgZzDFAkC5p+p
::POWDATA:GPD4fMiuyuHsW02z+FZ7rpW3KrhSDJYFjPKeyJBfeZ6MoRR+YHCkAhTM1Jt/OPU2xGVvt+dafLti
::POWDATA:nbKOIToDBU94iM+TAX9eMZ8HvSGIZdKw8X2tu+KafKdppt5pzzX7TidcY+O+XXFtgHyTf2rPNfWn
::POWDATA:Cq4UCA5QtcDdyHYjBKSVsgjCSh5CIMLrVuOjO+7/d7xpPf6/Y38Z8AyOt9fD9PGKdZEWS4rBfuLI
::POWDATA:oF1IiSCTN7WNjmBoxRnEAGPltiv/ZA3k29wH18B2wtXbfIVlkG/NtufarOBKigkrFUM0z6bhSWNk
::POWDATA:sRcohBixTwQC0eJ3/Xdex/p0s3SsrGGcf7BcZ35e1sgd+0W5Ng+VNVjfbl2/QWXt0tcPl7U+xx8p
::POWDATA:a2OGuKypyKNk+TpBy1qEdVrmuK+wcl3kZQ71rCjXKVnmHk+qMqd1Y+u6qsucySVTrvOPlrmGM78s
::POWDATA:c/OO/arMZWseK3O/vn2szJX65vEyt+jrJ8qclIWpch0+WeY84F+X68RTZa7A+lNlbH3l6TIWvfhM
::POWDATA:GbudfbaMCU79plwnp8tY2sZ0GaNZfa5cl54vYxvzL5SxgJnflr7zYy+WPtnmpXL99qXSlzmYKX1x
::POWDATA:mzOl72rt5dLXs/xK6UNYeLVch78vsTf+Q4lVJ14rsd36ayUWWnm9+NiLw3KdfaP4plN/LL7c5JvF
::POWDATA:99l4s/gKq2+VtnXp7WKz598p15k/FVs3PF7qBLblOuFKWdptffPWdufNxPsXy2O+Xiifu61vVoJI
::POWDATA:Z0RCSancnys50hBrI2guZO5R8N70Nl90EMHmxd3r3XLYud7NxYr1fAqibArtoHZ5/798GIK1KSIm
::POWDATA:kuQBXpLY235Vm/DkQWrPNZ0q1hN57DymBHltR/tw5X0WwLxIR7h33lE3vr9qV+37Gsi3uQ+uwbsV
::POWDATA:806gjrEIXrPluf8HEyiHSnAUuCAKXOhcHPvKr2WQb+3d9lybFVw6eu7ykjapZZ5P42medyJyfIo5
::POWDATA:d1Hr8fWyXXEtzILss+251mYr+lexERCaUhRkPu/GOMi53OPvPCAJC5Gr6K1/dXgCbjrRnmv5RMV+
::POWDATA:uMZHp4NFENtke5hG+6Y5hKlNMu/eJcfnwXaVX/i9phm+155r4b0KP8QFYy24IEaAdecYgjlnOUcx
::POWDATA:yGgCNPDWjfzGs+ezH3JlsxCLDR2mYnPwu6WOTsyWMr0+W8rAyomis8X3ynfs1j5tbaff4L+0a590
::POWDATA:dg4MkShizPNsSJ39QomCjVqCNwVN8Ji/21V+nIW29Nz7u+fH9Ps758fRkxX7HlgFNSeft+E1y+f0
::POWDATA:5B1GNEXRW+GEZlin3srZGZDv7Mn2XOcquLjUKaooECEC7J2MHmntPBLOSG/AMUyht/locx+AfB+0
::POWDATA:5zr7Qc1+qt4RAnZcyHz4hgW7YALL+/olrrSiee58X1zTp8DnOdWe68ypivUMNjiXT+fBikeoX2DM
::POWDATA:nQWu4LRj0uWDIfrb//JDkP3D9lxzH9asZ/BYpQjxpBBgx3NniMnb0gXIP0YpRBTlnLmt43RK/D/X
::POWDATA:tF7//7/ih++bntsH/1zNfPLERQCHlxhiECc6n+AGLZr2XuGIHdOpt/mTmyDf4M/tuab/XDMPChOi
::POWDATA:sEAJohYorxkpMJF3iKKOBAoh2tg4fFdcayDf5j64Bh9V+FMpCgpxISIQXIOfCB6IYTgg5XwiynEO
::POWDATA:pbcvrmWQb+2j9lybFVzWWy25jgjc4Hzeo7W5CEaAM9gGyVXSY+NpXXEtfAw+08ftudY+runvlyxG
::POWDATA:Q1HeVRLqF1VI8+hQkjFgziyLLPTFNfwEbvqkPdfyJzX9/drL7B0S6oCLKgN2I+QZFBJDyCwoLvu8
::POWDATA:Lp3PfuI1zeBk8WU2T5a2f+2D0lYunypty8KHxRYvzBWbNPxzqcP4o1LmJz4uZWT946LTlU+KDHvt
::POWDATA:k7d+up0fCdGKzMfpIaPzvosk7xvs87kJyudZvDaF8fHqruKVCZAVn949vxb/snN+DU9X9HNgpTTj
::POWDATA:kF8s242Y5xlChiHGXAC9WohYRv03F/bJmz1d/mavfY83Pmun3xDBZzV5dxOR56cSm5DFWubtXKjP
::POWDATA:+57T/s71mf0UdPjp7vrdOL2zflc+rdAvC9honRf2ZP9IcZuPJIMgXjpAtgEz21v8MQXX2fn2XIvz
::POWDATA:NfvGCucYh6g9H9YD5Ybm8UqHqKPQDuGkrO7NP5iEsjX1WXuu2c8qxhGkkYJ5iN+TyuNf4ClYqxjy
::POWDATA:TjOW8r7nYTQ/av182X949dOSx0vzRSfzn5Vn7FY/to7LbM78rV39iIpZDM06conmfYAIzUvgIOhz
::POWDATA:FCsZtTakN7/l68+b5pvPd9f30c931ve3n9esh3ZOeZMQ0/k8TBwyV15hlbTF0STJcW9cx78Ani/a
::POWDATA:c33zRYX/zFS0eXW3c97l/kiR5yl4ZIlXznjsBO9tPF9/2TTHv2zP9fWXFf4z0czlremjIVt+plbS
::POWDATA:IMJtlMFn37o3O330K/j+r9pzHf+qwn+2UgYdctVKo3MBTD4vjyJhGZXeUstlb+MY50C+o39tz6X/
::POWDATA:WjNvK8RgBEFE5129A9gz572H5igKYsCzoqK//i+Q79w+uI7+raI/knmBqQrIBwLxed500VrpkMHB
::POWDATA:ac6tTmXd4urITl/RnPu82JqzX5S6eebLUpbnvip5P/3XoqvB38qza/2478X/WSMV8f+e4yQgw2Bh
::POWDATA:d70Ntj1/u96mFyr0RoTI7QX4sU7luF4iZ3I/rk2ghXzeVBiV89mR3m4cnZ2LMaH5bNZ8duzkteUM
::POWDATA:0nwGWT4TdOGWclZWPpMnn12Vz+bIZ9jkMwDyWRZ5T/C8d/7G/WWP67ync95zOo+J572Rc590HkPM
::POWDATA:MUfuq82+bPa1cxuefcJcRnLbN1wosmc9vtjYJjQR9HCiyYcuPNPMNx82p+HdU41vyoBg0fc1zb2Z
::POWDATA:5e9Nc+iCvuPH/qMTc5+c+LB0iOXycenfD5rXGgY/ccObhxvSUPhJ4TfayO/0Xp5/bZO33VzZ9vxn
::POWDATA:PzoRT4WTn71kPxgJMpo3Bp9v/H3r765rDtJBOkgH6SAdpIN0kA7SQTpIB+kg/QOn/wHiIBpYAKAA
::POWDATA:AA==
