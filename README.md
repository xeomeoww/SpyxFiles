<p align="center">
  <img src="assets/cover.png" alt="SpyxFiles — a file manager for Windows 11. Windows key plus E." width="100%">
</p>

<p align="center">
  <strong>Open folders in SpyxFiles while you work. Close the last window to get Explorer back.</strong>
</p>

<p align="center">
  <a href="https://github.com/xeomeoww/SpyxFiles/releases/download/v1.3.1/SpyxFiles-1.3.1-Setup.exe"><img alt="Download SpyxFiles 1.3.1 for Windows x64" src="https://img.shields.io/badge/Download_for_Windows_x64-v1.3.1-3876ed?style=for-the-badge&amp;logo=github&amp;labelColor=171c29"></a>
</p>

<p align="center">
  <a href="https://github.com/xeomeoww/SpyxFiles/releases/tag/v1.3.1">Release notes</a> ·
  <a href="#getting-started">Setup</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="https://github.com/xeomeoww/SpyxFiles/issues">Report a problem</a>
</p>

## Getting started

1. Download [SpyxFiles-1.3.1-Setup.exe](https://github.com/xeomeoww/SpyxFiles/releases/download/v1.3.1/SpyxFiles-1.3.1-Setup.exe) for **Windows 11 x64**. The installer is unsigned. You can check its SHA-256 against the [release checksum](https://github.com/xeomeoww/SpyxFiles/releases/download/v1.3.1/SHA256SUMS.txt).
2. Run setup. Choose whether to create a desktop shortcut and whether SpyxFiles should handle folders and <kbd>Win</kbd> + <kbd>E</kbd> while open. Both options start checked on a fresh install.
3. Open SpyxFiles, press <kbd>Win</kbd> + <kbd>E</kbd>, then close the last file window and try the shortcut again. Explorer should now open, even if SpyxFiles stays in the tray.

**Upgrading from a SpyxFiles beta?** Back up any settings you want to keep, then uninstall the beta through Windows Installed apps before running this installer.

## Working with files

| Task | How SpyxFiles helps |
| --- | --- |
| Compare two folders | Open them side by side, then compare their contents, including subfolders. |
| Check a file before opening it | Select it and press <kbd>Space</kbd> for a DirectLook preview. |
| Work with archives | Browse an archive like a folder and extract the items you need. |
| Keep several locations open | Use tabs for projects and switch between panes without opening another window. |
| Use a custom desktop | Enable the optional dock and Start panel separately from folder routing. |

## Choose when Explorer opens

Under **Settings → Advanced → Integration**, choose the behavior you want.

| Preference | Always use SpyxFiles | Use SpyxFiles only while open |
| --- | :---: | :---: |
| Route folders to SpyxFiles until its last window closes | Off | On |
| Keep Windows Explorer as usual | Off | Off |
| Make SpyxFiles the persistent default | On | Off |

Temporary routing covers ordinary folder windows. Windows still handles system locations such as Control Panel. A folder window may appear briefly during handoff. The Start panel has its own dock setting. Full-screen behavior can vary by game.

## Keyboard shortcuts

| Keys | Action |
| --- | --- |
| <kbd>Win</kbd> + <kbd>E</kbd> | Open the active file manager |
| <kbd>Ctrl</kbd> + <kbd>T</kbd> | New tab |
| <kbd>Ctrl</kbd> + <kbd>W</kbd> | Close tab |
| <kbd>Ctrl</kbd> + <kbd>L</kbd> | Focus the address bar |
| <kbd>F2</kbd> | Rename the selected item |
| <kbd>F6</kbd> | Switch panes with the default key bindings |
| <kbd>Shift</kbd> + <kbd>F2</kbd> | Compare panes |
| <kbd>Space</kbd> | Preview the selected file |

## Uninstall

Finish active transfers, then go to **Windows Settings → Apps → Installed apps → SpyxFiles → Uninstall**. Use the uninstaller instead of deleting the program folder. It removes the installed files, shortcuts, local settings and cache. Back up any settings you want to keep. If you enabled the administrator helper, Windows may request approval to remove it.

## Build from source

Use 64-bit Windows, the stable Rust MSVC toolchain, Visual Studio Build Tools with Desktop development with C++ and a Windows SDK, Git, and NSIS 3. Run the following from the repository root in PowerShell.

```powershell
.\Build-SpyxFiles.ps1 -MakeNSIS "C:\Program Files (x86)\NSIS\makensis.exe"
```

The script builds the Windows binaries and packages them as `SpyxFiles-1.3.1-Setup.exe`. The Cargo workspace retains upstream target names. The installer assigns the SpyxFiles executable names expected at runtime.

## Credits and license

SpyxFiles is an independent Windows fork of [RustyFiles v1.3.1](https://github.com/gelenmedya/rustyfiles/releases/tag/v1.3.1) by Özer Güzel and contributors. This repository distributes the SpyxFiles build. Please report SpyxFiles issues [here](https://github.com/xeomeoww/SpyxFiles/issues).

The original [MIT license](LICENSE) is included. Bundled fonts retain their [license notices](crates/rf-app/assets/fonts).
