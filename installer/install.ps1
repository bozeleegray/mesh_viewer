<#
.SYNOPSIS
Setup wizard for Mesh Viewer on Windows 10 and 11 (macOS and Linux: install.sh). See installer/README.md.
.DESCRIPTION
Installs for the current user only. Missing programs are installed with winget; Windows asks for permission where
one of them needs administrator rights. Start it with install.cmd, or:
powershell -ExecutionPolicy Bypass -File install.ps1
.PARAMETER Yes
No questions: install what is missing, use the defaults.
.PARAMETER Check
Only report what is present and missing; change nothing.
.PARAMETER Uninstall
Remove the program; keep your models, tags and settings.
.PARAMETER Models
Library folder to open at the first start.
.PARAMETER NoPython
Do not install Python (it is needed for D&D items that are still modeled in Python).
.PARAMETER Desktop
Also put a shortcut on the desktop.
#>
[CmdletBinding()]
param([switch]$Yes, [switch]$Check, [switch]$Uninstall, [string]$Models, [switch]$NoPython, [switch]$Desktop)

# Works with the PowerShell 5.1 of Windows. Keep this file ASCII: 5.1 reads it in the local code page.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

if ($env:OS -ne 'Windows_NT') { Write-Host 'This script is for Windows. On macOS and Linux, start installer/install.sh.'; exit 1 }

$Repo = if ($env:MESH_VIEWER_REPO) { $env:MESH_VIEWER_REPO } else { 'https://github.com/bozeleegray/mesh_viewer.git' }
$Ref = if ($env:MESH_VIEWER_REF) { $env:MESH_VIEWER_REF } else { 'main' }
$MinRust = [version]'1.88'   # the newest one a package in Cargo.lock asks for (image); also in install.sh and README.md
$NeedGB = 8                  # free space for the build

$App = Join-Path $env:LOCALAPPDATA 'Programs\Mesh Viewer'
$Data = Join-Path $env:LOCALAPPDATA 'mesh_viewer'   # the program keeps its thumbnails here too
$Config = Join-Path $env:USERPROFILE '.mesh_viewer.json'
$StartMenu = Join-Path ([Environment]::GetFolderPath('Programs')) 'Mesh Viewer.lnk'
$DesktopLink = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Mesh Viewer.lnk'
$UninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\MeshViewer'

# ---- output and questions ----

function Step($text) { Write-Host "`n== $text ==" -ForegroundColor Cyan }
function Ok($text) { Write-Host '  [ok] ' -ForegroundColor Green -NoNewline; Write-Host $text }
function Miss($text) { Write-Host '  [missing] ' -ForegroundColor Yellow -NoNewline; Write-Host $text }
function Note($text) { Write-Host "  $text" }
function Warn($text) { Write-Host "  $text" -ForegroundColor Yellow }
function Die($text) { throw [System.OperationCanceledException]$text }

function Confirm-Step($question, $default = 'y') {   # the answer is yes with -Yes
    if ($Yes) { return $true }
    $hint = if ($default -eq 'y') { '[Y/n]' } else { '[y/N]' }
    while ($true) {
        $a = Read-Host "$question $hint"
        if (-not $a) { $a = $default }
        if ($a -match '^(y|yes)$') { return $true }
        if ($a -match '^(n|no)$') { return $false }
        Write-Host 'Please answer y or n.'
    }
}

# ---- what is there ----

function Have($name) { [bool](Get-Command $name -CommandType Application -ErrorAction SilentlyContinue) }

# Output of a program as text, or nothing if it fails. In 5.1, text on stderr must not count as an error.
function Get-Output($exe, [string[]]$arguments) {
    if (-not (Have $exe)) { return }
    $ErrorActionPreference = 'Continue'
    try { $out = & $exe @arguments 2>$null } catch { return }
    if ($LASTEXITCODE -eq 0) { $out -join "`n" }
}

function Test-Rust {
    (Have 'cargo') -and ((Get-Output 'rustc' @('--version')) -match '^rustc (\d+\.\d+)') -and ([version]$Matches[1] -ge $MinRust)
}
function Test-Compiler {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) { return $false }
    $part = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'ARM64' } else { 'x86.x64' }
    [bool](Get-Output $vswhere @('-latest', '-products', '*', '-requires', "Microsoft.VisualStudio.Component.VC.Tools.$part", '-property', 'installationPath'))
}
function Test-Python {
    # python.exe in WindowsApps only opens the Store; it fails here, as it should.
    foreach ($p in 'python', 'py') {
        if ((Get-Output $p @('-c', 'import sys, venv; print(sys.version_info >= (3, 9))')) -match 'True') { return $true }
    }
    $false
}

function Get-Missing {
    $missing = @()
    $checks = @(
        @('compiler', 'Microsoft C++ build tools', { Test-Compiler }),
        @('git', 'git', { Have 'git' }),
        @('cmake', 'CMake', { Have 'cmake' }),
        @('rust', "Rust $MinRust or newer", { Test-Rust })
    )
    if (-not $NoPython) { $checks += , @('python', 'Python 3.9 or newer (optional)', { Test-Python }) }
    foreach ($c in $checks) {
        if (& $c[2]) { Ok $c[1] } else { Miss $c[1]; $missing += $c[0] }
    }
    , $missing
}

# ---- installing what is missing ----

# The PATH of this window does not change when a program is installed: read it again.
function Update-Path {
    $cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
    $new = @([Environment]::GetEnvironmentVariable('Path', 'Machine'), [Environment]::GetEnvironmentVariable('Path', 'User'),
        (Join-Path $cargo 'bin'), (Join-Path $env:ProgramFiles 'CMake\bin'), (Join-Path $env:ProgramFiles 'Git\cmd')) -split ';'
    $old = $env:Path -split ';'
    $env:Path = ($old + ($new | Where-Object { $_ -and $old -notcontains $_ })) -join ';'
}

$Packages = @{
    compiler = 'Microsoft.VisualStudio.2022.BuildTools'; git = 'Git.Git'; cmake = 'Kitware.CMake'
    rust = 'Rustlang.Rustup'; python = 'Python.Python.3.13'
}
$Links = @{
    compiler = 'https://visualstudio.microsoft.com/visual-cpp-build-tools/ (choose "Desktop development with C++")'
    git = 'https://git-scm.com/download/win'; cmake = 'https://cmake.org/download/'
    rust = 'https://rustup.rs'; python = 'https://www.python.org/downloads/'
}

function Install-Missing($missing) {
    if ($missing -contains 'rust' -and (Have 'rustup')) {
        Note 'Rust, with rustup: the current stable version. Your default toolchain stays as it is.'
        if (-not (Confirm-Step 'Install it?')) { Die "Rust $MinRust or newer is needed." }
        & rustup toolchain install stable --profile minimal | Out-Host
        if ($LASTEXITCODE) { Die 'rustup could not install Rust (its message is above).' }
        $env:RUSTUP_TOOLCHAIN = 'stable'
        $missing = @($missing | Where-Object { $_ -ne 'rust' })
    }
    if (-not $missing) { return }
    if (-not (Have 'winget')) {
        $list = ($missing | ForEach-Object { "  $($Links[$_])" }) -join "`n"
        Die "winget (`"App Installer`" in the Microsoft Store) was not found. Install it, or install these yourself:`n$list`nThen start this wizard again."
    }
    Note 'With winget:'
    $missing | ForEach-Object { Note "  $($Packages[$_])" }
    if ($missing -contains 'compiler') { Note 'The C++ build tools are several GB, and Windows asks for permission to install them.' }
    if (-not (Confirm-Step 'Install these programs and accept their licenses?')) { Die 'they are needed to build Mesh Viewer.' }
    foreach ($m in $missing) {
        $a = @('install', '--id', $Packages[$m], '--exact', '--source', 'winget', '--accept-package-agreements', '--accept-source-agreements')
        if ($m -eq 'compiler') {
            $add = '--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
            if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { $add += ' --add Microsoft.VisualStudio.Component.VC.Tools.ARM64' }
            $a += @('--override', "--passive --wait --norestart $add")
        }
        if ($m -eq 'python') { $a += @('--scope', 'user') }
        Note "Installing $($Packages[$m]) ..."
        & winget @a | Out-Host
        # Judged by the check afterwards: winget also "fails" when the program is already there.
        if ($LASTEXITCODE) { Warn ('winget ended with code 0x{0:X8}' -f $LASTEXITCODE) }
    }
    Update-Path
    if ($missing -contains 'rust' -and (Have 'rustup') -and -not (Test-Rust)) {
        & rustup toolchain install stable --profile minimal | Out-Host
        $env:RUSTUP_TOOLCHAIN = 'stable'
    }
}

# ---- source, build, install ----

function Get-Source {
    $here = if ($PSScriptRoot) { Split-Path $PSScriptRoot -Parent }
    if ($here -and (Test-Path "$here\Cargo.toml") -and (Select-String -Quiet -Path "$here\Cargo.toml" -Pattern '^name = "mesh_viewer"')) {
        Ok "this copy of the source: $here"
        return $here
    }
    $src = Join-Path $Data 'source'
    if (Test-Path "$src\.git") {
        Note "Updating $src"
        & git -C $src fetch --depth 1 $Repo $Ref | Out-Host
        if (-not $LASTEXITCODE) { & git -C $src checkout -q --detach FETCH_HEAD | Out-Host }
        if ($LASTEXITCODE) { Die "could not update $src. If you changed files there, move them away; otherwise delete the folder and try again." }
    } else {
        Note "Downloading $Repo to $src"
        & git clone -c core.longpaths=true --depth 1 --branch $Ref $Repo $src | Out-Host
        if ($LASTEXITCODE) { Die 'could not download the source. Check the internet connection.' }
    }
    $src
}

function Show-Room {
    $drive = Get-PSDrive -Name $env:LOCALAPPDATA.Substring(0, 1)
    $free = [math]::Floor($drive.Free / 1GB)
    if ($free -ge $NeedGB) { Ok "$free GB free on the disk" } else { Warn "Only $free GB free; the build may need up to $NeedGB GB." }
    $mem = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB)
    if ($mem -ge 8) { Ok "$mem GB memory" } else { Warn "$mem GB memory: the build may run out. 8 GB or more is recommended." }
}

function Build($src) {
    Note 'The first build takes long: all D&D models are part of the program. Later ones only build what changed.'
    # Fixed here, so that the program is found whatever cargo's own configuration says.
    if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $src 'target' }
    Push-Location $src
    try { & cargo build --release --locked -p mesh_viewer | Out-Host } finally { Pop-Location }
    if ($LASTEXITCODE) { Die "the build failed; the compiler's message is above. If the memory ran out, close other programs and try again." }
    $exe = Join-Path $env:CARGO_TARGET_DIR 'release\mesh_viewer.exe'
    if (-not (Test-Path $exe)) { Die "the build did not produce $exe" }
    $exe
}

function New-Link($file) {
    $s = (New-Object -ComObject WScript.Shell).CreateShortcut($file)
    $s.TargetPath = "$App\mesh_viewer.exe"
    $s.WorkingDirectory = $env:USERPROFILE
    $s.Description = 'View STL and 3MF models'
    $s.Save()
}

function Install-Program($src, $exe) {
    New-Item -ItemType Directory -Force "$App\dnd", "$App\samples" | Out-Null
    try { Copy-Item $exe "$App\mesh_viewer.exe" -Force } catch { Die "could not write $App\mesh_viewer.exe. Close Mesh Viewer and start this wizard again. ($_)" }
    Copy-Item "$src\dnd\catalog.sqlite" "$App\dnd\catalog.sqlite" -Force
    Copy-Item "$src\samples\transparent_demo.3mf" "$App\samples\" -Force
    Copy-Item "$src\installer\install.ps1" "$App\install.ps1" -Force
    New-Link $StartMenu
    if ($Desktop) { New-Link $DesktopLink }

    $version = (Select-String -Path "$src\Cargo.toml" -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches[0].Groups[1].Value
    $size = [int]((Get-ChildItem $App -Recurse -File | Measure-Object Length -Sum).Sum / 1KB)
    New-Item -Path $UninstallKey -Force | Out-Null
    $values = @{
        DisplayName = 'Mesh Viewer'; DisplayVersion = $version; Publisher = 'mesh_viewer'; InstallLocation = $App
        DisplayIcon = "$App\mesh_viewer.exe"
        UninstallString = "powershell -NoProfile -ExecutionPolicy Bypass -File `"$App\install.ps1`" -Uninstall"
    }
    $values.Keys | ForEach-Object { New-ItemProperty -Path $UninstallKey -Name $_ -Value $values[$_] -Force | Out-Null }
    'NoModify', 'NoRepair' | ForEach-Object { New-ItemProperty -Path $UninstallKey -Name $_ -Value 1 -PropertyType DWord -Force | Out-Null }
    New-ItemProperty -Path $UninstallKey -Name EstimatedSize -Value $size -PropertyType DWord -Force | Out-Null
    Ok "program: $App\mesh_viewer.exe"
    Ok 'Start menu entry: Mesh Viewer'

    # Needs no window. A GUI program: wait for it explicitly.
    $out = [IO.Path]::GetTempFileName()
    try {
        $p = Start-Process "$App\mesh_viewer.exe" -ArgumentList '--dnd-model', 'list' -Wait -PassThru -RedirectStandardOutput $out
        if ($p.ExitCode -or -not (Get-Item $out).Length) { Die "the installed program does not start (code $($p.ExitCode))" }
    } finally { Remove-Item $out -ErrorAction SilentlyContinue }
    Ok 'the program starts'
}

function Set-Configuration {
    if (Test-Path $Config) {
        Ok "your settings are kept: $Config"
        if ($Models) { Note "Open $Models in the program: File > Open folder." }
    } elseif ($Models) {
        # UTF-8 without a byte order mark: the program could not read it with one.
        $text = "{`n  `"recent_libraries`": [$(ConvertTo-Json $Models)]`n}`n"
        [IO.File]::WriteAllText($Config, $text, (New-Object Text.UTF8Encoding $false))
        Ok "library folder: $Models"
    } else { Ok 'no library folder yet; choose one in the program: File > Open folder' }
}

function Remove-Program {
    Step 'Remove Mesh Viewer'
    $found = @($App, $StartMenu, $DesktopLink, (Join-Path $Data 'source'), $UninstallKey | Where-Object { Test-Path $_ })
    if (-not $found) { Note 'It is not installed for this user.'; return }
    $found | ForEach-Object { Note $_ }
    if (-not (Confirm-Step 'Remove these?' 'n')) { Die 'nothing was removed.' }
    # The program first: if it is open, this stops before anything else is gone.
    $exe = "$App\mesh_viewer.exe"
    if (Test-Path $exe) { try { Remove-Item $exe -Force } catch { Die "close Mesh Viewer first. ($_)" } }
    Set-Location $env:USERPROFILE
    $found | ForEach-Object { Remove-Item $_ -Recurse -Force }
    Ok 'removed'
    Note "Kept: your models and their tags, $Config, .mesh_viewer_dnd.sqlite beside it (campaigns),"
    Note 'Rust and the other programs. They may be used by others.'
}

function Main {
    if ($Uninstall) { Remove-Program; return 0 }
    if ($Models) {
        if (-not (Test-Path $Models -PathType Container)) { Die "there is no folder $Models" }
        $script:Models = (Resolve-Path $Models).ProviderPath
    }
    Update-Path

    Write-Host 'Mesh Viewer setup'
    Step '1/5 This computer'
    Ok "Windows $([Environment]::OSVersion.Version), $env:PROCESSOR_ARCHITECTURE"
    Show-Room
    $missing = Get-Missing
    if ($Check) {
        if ($missing) { Write-Host "`nThe wizard installs what is missing." } else { Write-Host "`nEverything is there." }
        if ($missing | Where-Object { $_ -ne 'python' }) { return 1 }
        return 0
    }
    Write-Host ''
    if (-not $Yes -and -not $Models -and -not (Test-Path $Config)) {
        while ($true) {
            $a = (Read-Host 'Folder with your STL and 3MF models (Enter: choose later in the program)').Trim('"', ' ')
            if (-not $a) { break }
            if (Test-Path $a -PathType Container) { $script:Models = (Resolve-Path $a).ProviderPath; break }
            Write-Host "There is no folder $a."
        }
    }
    if (-not $Yes -and -not $Desktop) { $script:Desktop = Confirm-Step 'Shortcut on the desktop?' }
    Note 'Mesh Viewer is built from source and installed for you alone, in'
    Note $App
    if (-not (Confirm-Step 'Continue?')) { Die 'nothing was installed.' }

    Step '2/5 Required programs'
    if ($missing) {
        Install-Missing $missing
        $missing = Get-Missing
        if ($missing | Where-Object { $_ -ne 'python' }) {
            Die 'something is still missing, see the list above. If it was just installed, restart Windows and start this wizard again.'
        }
    } else { Ok 'nothing to install' }

    Step '3/5 Source'
    $src = Get-Source
    Step '4/5 Build'
    $exe = Build $src
    Step '5/5 Install'
    Install-Program $src $exe
    Set-Configuration

    Step 'Mesh Viewer is installed'
    Note 'Start it from the Start menu.'
    if (-not $NoPython) { Note 'Items still modeled in Python need more packages: "Set up Python" in the program installs them.' }
    Note 'To update, get the new source and start this wizard again. To remove it: Settings > Apps, or install.cmd -Uninstall'
    0
}

try { $code = Main }
catch [System.OperationCanceledException] { Write-Host "`nStopped: $($_.Exception.Message)" -ForegroundColor Red; $code = 1 }
exit $code
