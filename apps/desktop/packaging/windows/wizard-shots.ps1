# Runs the installer with its wizard showing, screenshots each page a user sees, and clicks through.
# The pictures are uploaded by desktop-build.yml's windows-installs job, to be looked at: a silent
# install proves the files land, not what the first thing a Windows user sees looks like.
#
#   wizard-shots.ps1 <NPort-Setup-...exe> <out-dir> <lang>     lang: en, es, vi
param([string]$Setup, [string]$Out, [string]$Lang)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
New-Item -ItemType Directory -Force $Out | Out-Null

function Shot([string]$name) {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bitmap = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bitmap)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $bitmap.Save((Join-Path $Out "$Lang-$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bitmap.Dispose()
    Write-Output "shot $Lang-$name"
}
function Press([System.Diagnostics.Process]$p, [string]$keys) {
    (New-Object -ComObject WScript.Shell).AppActivate($p.Id) | Out-Null
    Start-Sleep -Milliseconds 400
    [System.Windows.Forms.SendKeys]::SendWait($keys)
}

$p = Start-Process $Setup -ArgumentList "/LANG=$Lang" -PassThru
Start-Sleep -Seconds 6
Shot '1-tasks'            # the only page before installing: the desktop shortcut, ticked
Press $p '{ENTER}'
Start-Sleep -Seconds 12
Shot '2-finished'         # the last page: the panel, and "Launch NPort", ticked
Press $p ' '              # untick launch, so the clean-up below has nothing running to stop
Press $p '{ENTER}'
if (-not $p.WaitForExit(60000)) { Shot '3-stuck'; $p | Stop-Process -Force; throw 'the wizard did not close' }

# Leave the machine as it was for the next language and for test-install.ps1.
$name = if ((Split-Path $Setup -Leaf) -like 'NPort-Staging-*') { 'NPort Staging' } else { 'NPort' }
$uninstaller = Join-Path $env:LOCALAPPDATA "Programs\$name\unins000.exe"
if (Test-Path $uninstaller) {
    $u = Start-Process $uninstaller -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -PassThru
    if (-not $u.WaitForExit(120000)) { Shot '4-uninstall-stuck'; $u | Stop-Process -Force; throw 'the uninstaller did not finish' }
}
Get-Process nport-desktop -ErrorAction SilentlyContinue | Stop-Process -Force
