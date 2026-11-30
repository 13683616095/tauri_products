# WisGit Windows Runner 以 SYSTEM 运行，Tauri 把 NSIS 解压到 C:\WINDOWS\System32\config\systemprofile。
# 32 位 makensis 访问该路径会被 WOW64 重定向，导致打包失败。此脚本把 NSIS 复制到系统目录外，
# 改写 Tauri 生成的 installer.nsi 中的工具路径，然后重新编译安装包。
$ErrorActionPreference = "Stop"
$src = Join-Path ([Environment]::GetFolderPath("LocalApplicationData")) "tauri\NSIS"
$dst = "C:\ci-tools\NSIS"
if (-not (Test-Path "$src\Bin\makensis.exe")) { throw "Tauri NSIS not found: $src" }
if (Test-Path $dst) { Remove-Item -Recurse -Force $dst }
$rc = (Start-Process robocopy -NoNewWindow -Wait -PassThru -ArgumentList @($src, $dst, "/E", "/NFL", "/NDL", "/NJH", "/NJS", "/NP")).ExitCode
if ($rc -ge 8) { throw "copy NSIS failed: $rc" }

$nsi = Get-ChildItem -Recurse -Filter installer.nsi "src-tauri\target" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($null -eq $nsi) { throw "installer.nsi not found" }
$text = Get-Content $nsi.FullName -Raw
$text = [regex]::Replace($text, [regex]::Escape($src), $dst.Replace('\', '\\').Replace('$', '$$'), "IgnoreCase")
Set-Content $nsi.FullName $text -Encoding utf8BOM
Select-String -Path $nsi.FullName -Pattern "systemprofile" | ForEach-Object { Write-Output "WARN still references system path: $($_.Line)" }

Set-Location $nsi.DirectoryName
& "$dst\Bin\makensis.exe" -V3 -INPUTCHARSET UTF8 -OUTPUTCHARSET UTF8 $nsi.Name
exit $LASTEXITCODE
