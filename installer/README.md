# Setup wizard

Installs Mesh Viewer on macOS, Linux and Windows: it looks at what is on the computer, installs the programs that are
missing, builds Mesh Viewer from source and puts it in the applications or Start menu. It asks before it installs anything.

## Before you start

| | macOS | Linux | Windows |
|---|---|---|---|
| System | one that Homebrew supports, if CMake or Python is missing | with apt, dnf, pacman or zypper; a desktop (X11 or Wayland) | 10 or 11 with winget ("App Installer" in the Microsoft Store) |
| Administrator rights | for Homebrew, if it is missing | for the packages, if some are missing | for the C++ build tools, git and CMake, if missing |

On all three:

* a graphics driver with OpenGL 3.3,
* an internet connection, also when everything is installed: the build downloads Rust packages and the Manifold library,
* about 8 GB of free disk space, more on Windows if the C++ build tools are missing,
* 8 GB of memory, better 16: compiling the D&D models takes several GB,
* time: the first build compiles every D&D model with optimization. Let it run in the background.

The rest is up to the wizard: a C++ compiler (Apple's command line tools, the distribution's, or the Visual Studio 2022
Build Tools), git, CMake, Rust 1.88 or newer, on Linux the development files of GTK 3, xkbcommon and Wayland, and Python
3.9 or newer. Python is optional, for D&D items that are still modeled in Python.

## Start it

From a copy of this repository:

* **macOS, Linux:** `installer/install.sh`
* **Windows:** double-click `installer\install.cmd`

Without one (the wizard then downloads the source itself):

    # macOS, Linux
    curl -fsSLO https://raw.githubusercontent.com/bozeleegray/mesh_viewer/main/installer/install.sh
    bash install.sh

    # Windows, in PowerShell
    irm https://raw.githubusercontent.com/bozeleegray/mesh_viewer/main/installer/install.ps1 -OutFile install.ps1
    powershell -ExecutionPolicy Bypass -File install.ps1

| Option | Windows | |
|---|---|---|
| `--check` | `-Check` | only report what is present and missing |
| `--yes` | `-Yes` | no questions: install what is missing, use the defaults |
| `--models FOLDER` | `-Models FOLDER` | library folder to open at the first start |
| `--no-python` | `-NoPython` | leave Python out |
| | `-Desktop` | also a shortcut on the desktop |
| `--uninstall` | `-Uninstall` | remove the program |

To update, get the new source (`git pull`) and start the wizard again; without a copy of the repository, only start it again.

## What goes where

Everything is installed for your user only.

| | Program and D&D catalog | Started from |
|---|---|---|
| macOS | `~/Applications/Mesh Viewer.app` | Applications folder, Spotlight |
| Linux | `~/.local/share/mesh_viewer/` | applications menu, `mesh-viewer` (`~/.local/bin`) |
| Windows | `%LOCALAPPDATA%\Programs\Mesh Viewer\` | Start menu |

The source, if the wizard downloads it, is in `source` in `~/Library/Application Support/mesh_viewer`,
`~/.local/share/mesh_viewer` or `%LOCALAPPDATA%\mesh_viewer`. It takes several GB after the build and makes updates faster.

The library folder is written to `~/.mesh_viewer.json` if that file does not exist yet; existing settings are never changed.
Removing the program keeps your models, tags, settings and campaigns, and also Rust and the other programs.

## If it stops

* **Killed, signal 9, out of memory:** close other programs and start the wizard again; it continues where it stopped.
* **A program is missing although it was just installed (Windows):** restart Windows, then start the wizard again.
* **The package manager finds no package or cannot download it (Linux):** update the system first.
* **"Could not open the window":** the graphics driver has no OpenGL 3.3; update it. Virtual machines and remote desktops
  often have none.

## Tests

`installer/test.sh` tries the steps of `install.sh` with a stand-in for the compiler, in a few seconds.
`.github/workflows/installer.yml` runs the whole installation on macOS, Windows and four Linux distributions when these
files change. It compiles without optimization, to save time.
