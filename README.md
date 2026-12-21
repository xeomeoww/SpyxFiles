<p align="center">
  <img src="assets/SpyxFiles.png" alt="SpyxFiles logo" width="112">
</p>

<h1 align="center">SpyxFiles</h1>

<p align="center"><strong>A fast file explorer for Windows 11, built in Rust.</strong><br>
Browse two folders side by side, peek inside archives and preview files with a tap of the spacebar.</p>

<p align="center">
  <a href="https://github.com/xeomeoww/SpyxFiles/releases/download/v1.3.12/SpyxFiles-1.3.12-Setup.exe"><img alt="Download SpyxFiles 1.3.12 for Windows x64" src="https://img.shields.io/badge/Download_for_Windows_x64-v1.3.12-3876ed?style=for-the-badge&amp;logo=github&amp;labelColor=171c29"></a>
</p>

<p align="center">
  <a href="https://github.com/xeomeoww/SpyxFiles/releases/tag/v1.3.12">Release notes</a> ·
  <a href="#how-fast">Performance</a> ·
  <a href="#what-it-does">Features</a> ·
  <a href="#directlook">DirectLook</a> ·
  <a href="#ferry">Ferry</a> ·
  <a href="#getting-started">Setup</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="https://github.com/xeomeoww/SpyxFiles/issues">Report a problem</a>
</p>

| Find files fast | Work across folders | Preview before you open |
| :--- | :--- | :--- |
| Search by name across drives. Pin a project or tag files by color so you can get back to them quickly. | Drag a tab into its own window, compare two panes, or gather files on the Shelf before moving them together. | Press **Space** to preview a file. Select two images and press **Space** again to compare them side by side. |

<img src="assets/projects-dark.png" width="100%" alt="Projects folder in Details view with pinned folders, file types, sizes and modification dates">

*Details view with the optional HyperGlass background. [Upstream interface example](https://github.com/gelenmedya/rustyfiles/blob/v1.3.1/docs/readme/projects-dark.png).*

## How fast

![Upstream folder-opening results for 100,000 files. RustyFiles took 101 ms running in the background and 237 ms from a fresh start. Windows File Explorer took 1,148 ms.](assets/folder-times.svg)

SpyxFiles builds on [RustyFiles](https://github.com/gelenmedya/rustyfiles/tree/v1.3.1#how-fast). The chart shows the original project's published measurements for **RustyFiles 1.1.5**. SpyxFiles performance can differ. To check your own machine, open **Settings → Speed test**.

<details>
<summary><strong>Folder sizes, timings and test setup</strong></summary>

| Folder | RustyFiles already running | RustyFiles fresh start | Windows File Explorer |
| :--- | ---: | ---: | ---: |
| Empty | 52 ms | 180 ms | 972 ms |
| 1,000 files | 52 ms | 195 ms | 1,147 ms |
| 10,000 files | 55 ms | 216 ms | 1,088 ms |
| 100,000 files | 101 ms | 237 ms | 1,148 ms |
| 2,000 pictures | 49 ms | 191 ms | 1,152 ms |

The upstream team timed how long it took for a new window to display a stable folder listing. Each result is the median of three runs after a warm-up on a Windows 11 PC with a Ryzen 7 9800X3D, 32 GB of RAM and an NVMe SSD. Windows had cached the files in both cases. A fresh start means the app process had to launch.

[Published results and methodology](https://github.com/gelenmedya/rustyfiles/blob/v1.3.1/README.md#how-fast) · [Speed test source](crates/rf-win/src/bench.rs)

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

In 1.3.12, search Settings for **Game Mode** or **Marvel Rivals** to open the [Game Mode controls](#game-mode-for-marvel-rivals).

</details>

## Getting started

1. Download [SpyxFiles-1.3.12-Setup.exe](https://github.com/xeomeoww/SpyxFiles/releases/download/v1.3.12/SpyxFiles-1.3.12-Setup.exe) for **Windows 11 x64**. The installer is unsigned. You can check its SHA-256 against the [release checksum](https://github.com/xeomeoww/SpyxFiles/releases/download/v1.3.12/SHA256SUMS.txt).
2. Run setup. Choose whether to create a desktop shortcut and whether SpyxFiles should handle folders and <kbd>Win</kbd> + <kbd>E</kbd> while open. Both options start checked on a fresh install.
3. Open SpyxFiles, press <kbd>Win</kbd> + <kbd>E</kbd>, then close the last file window and try the shortcut again. Explorer should now open, even if SpyxFiles stays in the tray.

**Upgrading from a SpyxFiles beta?** Back up any settings you want to keep, then uninstall the beta through Windows Installed apps before running this installer.

## Game Mode for Marvel Rivals

Enable the Dock and its Start menu during setup or in **Settings → Dock and shell → Dock**. Select **Manage Game Mode** and approve the Windows prompt once using your own administrator account. Tap the Windows key to open SpyxFiles Start and tap again to return to the game.

Game Mode installs a helper in Program Files and creates a per-user scheduled task that runs with administrator privileges at sign-in. It watches for Marvel Rivals and the running SpyxFiles Dock. Keep the Dock running with Windows-key handling enabled. Other games have not been tested.

Use **Manage Game Mode** again to remove the helper and task. Uninstalling SpyxFiles also requests their removal. Windows will ask for administrator approval.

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

Use 64-bit Windows, the stable Rust MSVC toolchain, Visual Studio Build Tools with Desktop development with C++ and a Windows SDK, Git, the .NET Framework 4.x C# compiler, and NSIS 3. Run the following from the repository root in PowerShell.

```powershell
.\Build-SpyxFiles.ps1 -MakeNSIS "C:\Program Files (x86)\NSIS\makensis.exe"
```

The script builds the Windows binaries and packages them as `SpyxFiles-1.3.12-Setup.exe`. The Cargo workspace retains upstream target names. The installer assigns the SpyxFiles executable names expected at runtime.

## Credits and license

SpyxFiles is an independent Windows fork of [RustyFiles v1.3.1](https://github.com/gelenmedya/rustyfiles/releases/tag/v1.3.1) by Özer Güzel and contributors. This repository distributes the SpyxFiles build. Please report SpyxFiles issues [here](https://github.com/xeomeoww/SpyxFiles/issues).

The original [MIT license](LICENSE) is included. Bundled fonts retain their [license notices](crates/rf-app/assets/fonts).
