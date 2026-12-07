# Installs, upgrades and uninstalls NPort the way a user would, and checks each promise the installer
# makes. Run by desktop-build.yml's windows-installs job; safe on a dev machine only if you do not mind
# NPort being installed and removed for your user.
#
#   test-install.ps1 <NPort-Setup-...exe>
param([string]$Setup)
$ErrorActionPreference = 'Stop'
$started = Get-Date

$name = if ((Split-Path $Setup -Leaf) -like 'NPort-Staging-*') { 'NPort Staging' } else { 'NPort' }
$app = Join-Path $env:LOCALAPPDATA "Programs\$name"
$exe = Join-Path $app 'nport-desktop.exe'
$startMenu = Join-Path ([Environment]::GetFolderPath('Programs')) "$name.lnk"
$desktop = Join-Path ([Environment]::GetFolderPath('Desktop')) "$name.lnk"
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

function Check([bool]$ok, [string]$what) {
    if (-not $ok) { throw "FAILED: $what" }
    Write-Output "ok: $what"
}
# Every installer run is bounded: a silent setup that waits on a dialog nobody can see would
# otherwise hold the job until its timeout and say nothing. On a timeout, the screen and the log say
# what it was waiting for.
function Shot([string]$name) {
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bitmap = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bitmap)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    New-Item -ItemType Directory -Force wizard | Out-Null
    $bitmap.Save("wizard/stuck-$name.png", [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bitmap.Dispose()
}
function Run([string]$exe, [string[]]$arguments, [string]$log, [string]$what) {
    $p = Start-Process $exe -ArgumentList $arguments -PassThru
    if (-not $p.WaitForExit(180000)) {
        Shot $what
        if ($log -and (Test-Path $log)) { Get-Content $log | Select-Object -Last 40 }
        Get-Process | Where-Object { $_.MainWindowTitle } | Format-Table Id, ProcessName, MainWindowTitle -AutoSize | Out-String | Write-Output
        $p | Stop-Process -Force
        throw "$what did not finish in 3 minutes"
    }
    if ($p.ExitCode -ne 0) {
        if ($log -and (Test-Path $log)) { Get-Content $log | Select-Object -Last 40 }
        throw "$what exited with $($p.ExitCode)"
    }
}
function Install([string]$log) {
    Run $Setup @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=$log") $log (Split-Path $log -LeafBase)
}
function Running { @(Get-Process nport-desktop -ErrorAction SilentlyContinue).Count -gt 0 }

Install "$env:RUNNER_TEMP\install.log"
Check (Test-Path $exe) "the app is in $app, a folder the user owns, so the updater can swap it"
Check (Test-Path (Join-Path $app 'nport.ico')) 'the icon is installed beside it'
# build.rs's resource: without it Task Manager says nport-desktop.exe and a pinned taskbar button is blank.
Check ((Get-Item $exe).VersionInfo.ProductName -eq 'NPort') 'the exe carries its name (version resource embedded)'
Add-Type -AssemblyName System.Drawing
Check ($null -ne [System.Drawing.Icon]::ExtractIcon($exe, 0, 32)) 'the exe carries its own icon'
Check (Test-Path $startMenu) "Start menu shortcut $startMenu"
Check (Test-Path $desktop) "desktop shortcut $desktop (checked by default)"
$target = (New-Object -ComObject WScript.Shell).CreateShortcut($desktop).TargetPath
Check ($target -eq $exe) "the desktop shortcut opens $exe (it opens $target)"
$uninstall = Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' |
    Where-Object { (Get-ItemProperty $_.PSPath).DisplayName -eq $name }
Check ($null -ne $uninstall) "listed in Apps & features as $name"

# The app must start from where it was installed and stay up.
Start-Process $exe
Start-Sleep -Seconds 8
Check (Running) 'the installed app starts and stays up'

# An upgrade over a running copy: Restart Manager must close it, or the exe cannot be replaced.
Install "$env:RUNNER_TEMP\upgrade.log"
Check (Test-Path $exe) 'reinstalling over a running copy succeeds'

Start-Process $exe
Start-Sleep -Seconds 8
Check (Running) 'the app starts again after the upgrade'
# As login.rs does it: a fresh profile may have no Run key yet, and the app creates it.
if (-not (Test-Path $runKey)) { New-Item $runKey | Out-Null }  # not -Force: on a key it erases the values
Set-ItemProperty $runKey -Name 'NPort' -Value "`"$exe`""

$uninstaller = Join-Path $app 'unins000.exe'
Run $uninstaller @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=$env:RUNNER_TEMP\uninstall.log") "$env:RUNNER_TEMP\uninstall.log" 'uninstall'
Write-Output 'ok: the uninstaller finished and exited 0'
# The uninstaller copies itself to %TEMP% and finishes there, so give it a moment to delete the folder.
for ($i = 0; $i -lt 20 -and (Test-Path $exe); $i++) { Start-Sleep -Milliseconds 500 }
Check (-not (Test-Path $exe)) 'uninstalling removes the app, though it was running'
Check (-not (Running)) 'no copy is left running'
Check (-not (Test-Path $startMenu)) 'the Start menu shortcut is gone'
Check (-not (Test-Path $desktop)) 'the desktop shortcut is gone'
Check ($null -eq (Get-ItemProperty $runKey -Name 'NPort' -ErrorAction SilentlyContinue)) 'the open-at-login value is gone'
Write-Output 'installer: all checks passed'
# Whatever this script started and is still running. On Windows a step does not end while a process
# holding its output is alive, so a straggler here is the likeliest cause of a step that never finishes.
Get-Process | Where-Object { try { $_.StartTime -gt $started } catch { $false } } |
    Format-Table Id, ProcessName, StartTime, Path -AutoSize | Out-String -Width 200 | Write-Output
