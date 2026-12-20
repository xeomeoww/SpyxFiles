<p align="center">
  <img src="assets/cover.png" alt="SpyxFiles — a file manager for Windows 11. Windows key plus E." width="100%">
</p>

<p align="center">
  <strong>Open folders in SpyxFiles while you work. Close the last window to get Explorer back.</strong>
</p>

<p align="center">
  <a href="https://github.com/xeomeoww/SpyxFiles/releases/download/v1.3.3/SpyxFiles-1.3.3-Setup.exe"><img alt="Download SpyxFiles 1.3.3 for Windows x64" src="https://img.shields.io/badge/Download_for_Windows_x64-v1.3.3-3876ed?style=for-the-badge&amp;logo=github&amp;labelColor=171c29"></a>
</p>

<p align="center">
  <a href="https://github.com/xeomeoww/SpyxFiles/releases/tag/v1.3.3">Release notes</a> ·
  <a href="#folder-routing">Win + E</a> ·
  <a href="#what-it-does">Features</a> ·
  <a href="#directlook">DirectLook</a> ·
  <a href="#ferry">Ferry</a> ·
  <a href="#getting-started">Setup</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="https://github.com/xeomeoww/SpyxFiles/issues">Report a problem</a>
</p>

## Folder routing

<img src="assets/routing.png" width="100%" alt="With temporary routing on, Win+E opens SpyxFiles until the last file window closes. Then it opens Explorer.">

Choose **Use SpyxFiles only while open** during setup. Keep **Always use SpyxFiles** off so Explorer takes over when you close the last file window. [See all three modes](#choose-when-explorer-opens).

## How fast

Open **Settings → Speed test** to compare file managers on your PC. Try an empty folder first, then a large folder to see how the file count affects opening time.

<details>
<summary><strong>How to read the results</strong></summary>

The timer starts when a folder is requested. SpyxFiles watches the test window and waits for the image to stay unchanged for half a second. It reports the time of the last visible change, excluding that final wait.

Compare runs with the same folders and background settings. Starting a new process and opening a window in an already running app measure different things. [View the measurement code](crates/rf-win/src/bench.rs).

</details>

## What it does

<img src="assets/grid.png" width="100%" alt="A folder in thumbnail view with an image selected and its dimensions in the preview pane">

*Thumbnail browsing and the preview pane. Interface example from the [upstream project](https://github.com/gelenmedya/rustyfiles/tree/v1.3.1/docs/readme).*

- **Browse** in tabs, split the window into two panes, or drag a tab into a window of its own. Switch between details, list, grid, columns and photos.
- **Organize** a batch of files with rename rules or color tags. Use the Shelf to collect items from several folders before moving them together.
- **Find** files by name, or press <kbd>Alt</kbd> + <kbd>Space</kbd> for quick access to apps, bookmarks and Windows settings. Another app may already own this shortcut.
- **Open archives** like folders. Browse ZIP, 7z, RAR, TAR and ISO files, or edit supported ZIP, 7z and TAR archives in place.
- **Convert** a file from its right-click menu. Available output formats depend on the selection.

<details>
<summary><strong>Compare folders, check disk space and connect to a server</strong></summary>

### Compare two folders

Open one folder in each pane and press <kbd>Shift</kbd> + <kbd>F2</kbd>. Include subfolders to find differences deeper in the tree. Press <kbd>F6</kbd> to move between panes with the standard shortcuts.

### Find large folders

Use **Calculate size** when you need the total for one folder. For a whole drive, open **Show disk usage** to see a treemap. Larger blocks represent items using more space.

### Browse remote files

Open a Windows network share from the address bar, or use **Connect to Server** for FTP and SFTP. Keep a local folder in the other pane to compare the two locations.

</details>

## DirectLook

Select a file and press <kbd>Space</kbd>. Use the arrow keys to preview neighboring files without closing the preview. Select two images first to compare them side by side.

| Selection | Preview |
| --- | --- |
| Photos and illustrations | Image viewer with zoom |
| Video and audio | Playback controls |
| Text and source code | Selectable text with code highlighting |
| Archives | Contents before extraction |
| Other files | File details |

DirectLook runs in its own process. Enable **Settings → DirectLook** if you also want Space previews on the desktop and in Explorer.

## Ferry

Move a folder to another computer on the same network. Turn on **Settings → Ferry** on both devices, then right-click the folder and choose **Send with Ferry**.

<img src="assets/ferry.png" width="100%" alt="Illustration of two computers displaying the same six-digit Ferry pairing code">

<details>
<summary><strong>Pair devices and manage who can see this PC</strong></summary>

1. Open Ferry settings on both computers so they can find each other. For a new device, you can enable discovery for ten minutes.
2. Select **Pair** and compare the six digits on both displays. Accept only if they match.
3. Return to paired-device visibility when finished. Use **Test speed** to measure the connection before sending a large folder.

Transfers go directly between the computers. Ferry can resume an interrupted transfer and checks the received file before giving it its final name.

</details>

## HyperDownload

Install **HyperDownload** from **Settings → Add-ons** to manage downloads in a separate process. Pause a large download, resume it later, or use a magnet link. Supported videos can open in DirectLook while downloading.

## Add-ons

Optional tools install separately. Select an entry in **Settings → Add-ons** to see its details before installing.

| Tool | Use it for |
| --- | --- |
| [HyperDownload](https://github.com/gelenmedya/hyperdownload) | Download queues, resumable transfers and torrents |
| [HyperTask](https://github.com/gelenmedya/hypertask) | Inspect running processes and resource use |
| [inalterm](https://github.com/gelenmedya/inalterm) | Open a GPU-rendered terminal in the current folder |

The **Themes** section lets you install and apply a color scheme.

## Experimental desktop features

The dock, Start panel and desktop are optional. You can try the dock while Explorer remains the Windows shell. You do not need to replace the shell to use temporary folder routing.

<img src="assets/shell.png" width="100%" alt="Start panel at left, HyperSearch in the middle, and the control center above the dock at right">

*Composite of three [upstream desktop screenshots](https://github.com/gelenmedya/rustyfiles/blob/v1.3.1/docs/readme/shell.png). These panels open separately.*

<details>
<summary><strong>Start, HyperSearch, HyperGlass and the dock</strong></summary>

- **Start** shows pinned apps and recent items. Enable the dock and its Windows-key option if you want the custom panel when you tap <kbd>Win</kbd>.
- **HyperSearch** brings app and file search to the keyboard.
- **Dock** groups the launcher, running apps and system controls. Auto-hide leaves more screen space for the active app.
- **HyperGlass** draws translucent backgrounds behind desktop panels.
- **Desktop** can display files and shortcuts. Changing the Windows shell is a separate experimental setting.

Version 1.3.3 changes how the Dock handles a Windows-key tap and restores the search field if Windows Start or Search takes focus as the panel opens. The default file manager now redirects disk folders and drives while leaving Control Panel navigation to Windows. Full-screen games may handle keyboard input differently.

</details>

## Getting started

1. Download [SpyxFiles-1.3.3-Setup.exe](https://github.com/xeomeoww/SpyxFiles/releases/download/v1.3.3/SpyxFiles-1.3.3-Setup.exe) for **Windows 11 x64**. The installer is unsigned. You can check its SHA-256 against the [release checksum](https://github.com/xeomeoww/SpyxFiles/releases/download/v1.3.3/SHA256SUMS.txt).
2. Run setup. Choose whether to create a desktop shortcut and whether SpyxFiles should handle folders and <kbd>Win</kbd> + <kbd>E</kbd> while open. Both options start checked on a fresh install.
3. Open SpyxFiles, press <kbd>Win</kbd> + <kbd>E</kbd>, then close the last file window and try the shortcut again. Explorer should now open, even if SpyxFiles stays in the tray.

**Upgrading from a SpyxFiles beta?** Back up any settings you want to keep, then uninstall the beta through Windows Installed apps before running this installer.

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

The script builds the Windows binaries and packages them as `SpyxFiles-1.3.3-Setup.exe`. The Cargo workspace retains upstream target names. The installer assigns the SpyxFiles executable names expected at runtime.

## Credits and license

SpyxFiles is an independent Windows fork of [RustyFiles v1.3.1](https://github.com/gelenmedya/rustyfiles/releases/tag/v1.3.1) by Özer Güzel and contributors. This repository distributes the SpyxFiles build. Please report SpyxFiles issues [here](https://github.com/xeomeoww/SpyxFiles/issues).

The original [MIT license](LICENSE) is included. Bundled fonts retain their [license notices](crates/rf-app/assets/fonts).
