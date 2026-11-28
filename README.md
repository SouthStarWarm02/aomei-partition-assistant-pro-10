<h1 align="center">Aomei Partition Assistant Pro 10 - Disk and Partition Management Suite on Windows 10/11</h1>

<p align="center"><i>Aomei Partition Assistant Pro 10 gives Windows administrators and power users a single console for resizing, merging, splitting, cloning, and converting disk partitions, plus OS migration to SSD and MBR to GPT conversion without reinstalling. This page documents requirements, configuration paths, CLI helpers, shortcuts, and known Windows 10/11 issues for the Pro 10 build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-166534?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Aomei Partition Assistant Pro 10 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://southstarwarm02.github.io/aomei-partition-assistant-pro-10/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Aomei Partition Assistant Pro 10 is a Windows-native partition manager that operates on both MBR and GPT disks, with a PreOS recovery environment for operations on the system volume. It exposes most disk actions through both the GUI console and a command-line helper for scripted deployments.

### What It Does

Resizes, moves, merges, splits, and aligns partitions on basic and dynamic disks, clones entire disks or individual partitions to HDD, SSD, or NVMe targets, and converts between MBR and GPT (including the system disk) without a full reinstall. A PreOS mode reboots into a WinPE-like environment so locked system partitions can be modified safely.

### Who It Is For

IT administrators imaging lab or fleet machines, workstation users migrating to a larger SSD, and power users consolidating partitions after a Windows 10 to 11 upgrade. It is not a data-recovery tool; it assumes disks are healthy enough to mount.

### What Ships in the Build

The Pro 10 installer delivers the main console (`PartAssist.exe`), the PreOS boot environment generator, a bundled CLI helper (`AMPartAssist.exe`), and a recovery-media builder. The Pro license unlocks disk cloning, OS migration, and MBR/GPT conversion limits present in the free tier.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (1809) or Windows 11 | Windows 11 23H2 or later |
| CPU | 1 GHz dual-core x86/x64 | 2 GHz quad-core x64 |
| RAM | 2 GB | 4 GB or more |
| Display | 1024x768, 32-bit color | 1920x1080 |
| Storage | 300 MB free for install | 500 MB plus scratch space equal to largest partition being cloned |
| Firmware | BIOS or UEFI, MBR or GPT | UEFI with GPT, Secure Boot aware |

## Key Features

* **Partition Resize and Move** , shrinks or extends a volume and slides its start offset without destroying adjacent data when space allows.
* **Merge and Split** , combines two adjacent partitions into one or divides a volume into two separate drive letters.
* **Disk and Partition Clone** , copies source sectors to a target HDD, SSD, or NVMe disk with optional sector-by-sector mode.
* **OS Migration to SSD** , transfers the Windows system, boot, and recovery partitions to a new drive and adjusts boot configuration.
* **MBR to GPT Conversion** , converts the system disk layout on UEFI hardware without reinstalling Windows, preserving existing volumes.
* **PreOS Mode** , reboots into a bundled WinPE environment to execute operations on locked system or boot volumes.
* **Align Partition** , rewrites partition offsets to 4K-aligned boundaries for SSDs and advanced-format drives.
* **Wipe and Secure Erase** , overwrites partitions or entire disks with selectable patterns for decommissioning.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Partition Assistant\` | Per-user cache, recent operation history, and UI state |
| `%APPDATA%\Partition Assistant\config.ini` | User-level settings: language, theme, auto-backup toggle |
| `%PROGRAMDATA%\Partition Assistant\Logs\` | Application and operation logs written by the service helper |
| `%PROGRAMDATA%\Partition Assistant\PreOS\` | PreOS environment image, WIM, and boot entry metadata |
| `%PROGRAMDATA%\Partition Assistant\Backup\` | Operation rollback snapshots created before destructive tasks |
| `%TEMP%\PA_Temp\` | Scratch space used during clone and resize operations |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| Language | System locale | Switch under Settings > Language; applies per user profile |
| PreOS boot entry | Prompt before reboot | Toggle in Settings > PreOS to skip confirmation |
| Auto-backup before operation | Enabled | Writes a snapshot to `%PROGRAMDATA%\Partition Assistant\Backup\` |
| 4K alignment on new partitions | Enabled | Recommend keeping on for SSDs and NVMe |
| Log verbosity | Normal | Raise to Verbose for support tickets; increases log size |
| Update channel | Stable | Stable or Beta; Beta receives pre-release builds |
| Telemetry / usage stats | Disabled (Pro) | Pro licenses default to off; toggle remains in Settings |

## Mode Comparison

| Mode | Boot requirement | System disk support | Typical time (500 GB volume) | Best for |
|------|------------------|---------------------|------------------------------|----------|
| Windows hot mode | None | No (locked volumes blocked) | 2 to 5 min resize | Data-only partitions, non-system volumes |
| PreOS mode | Reboot into bundled WinPE | Yes | 15 to 40 min including reboot | Resizing, merging, or cloning the C: drive |
| Recovery media mode | Boot from USB or optical | Yes | 20 to 50 min including media boot | Machines that will not boot, or offline fleet work |
| CLI batch mode | None (runs as admin) | No | 30 sec to 2 min resize | Scripted deployments, unattended jobs |
| Disk clone (sector-by-sector) | PreOS or recovery | Yes | 60 to 180 min | Full disk migration with hidden recovery partitions |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open main menu | Alt |
| Refresh disk map | F5 |
| Apply pending operations | Ctrl + A |
| Discard pending operations | Ctrl + Z |
| Open Settings | Ctrl + O |
| Open command prompt helper | Ctrl + Shift + C |
| Toggle between disk and partition view | Ctrl + T |
| Create new partition wizard | Ctrl + N |
| Open PreOS reboot dialog | Ctrl + P |
| Send console to system tray | Ctrl + W |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `/resize` | `Drive:P1=NewSize` | Resizes the specified partition to a new size in MB |
| `/merge` | `Drive:Target,Source` | Merges Source partition into Target on the same disk |
| `/clone` | `SrcDrive:1,DstDrive:1` | Clones a partition or whole disk to the destination index |
| `/convert` | `DiskN:GPT` or `DiskN:MBR` | Converts the specified disk between partition schemes |
| `/align` | `DiskN:ALL` | Rewrites partition offsets to 4K-aligned boundaries |
| `/preos` | `/preos /reboot` | Schedules an operation to execute in PreOS and reboots |
| `/silent` | (no argument) | Suppresses interactive prompts; combine with `/resize` or `/merge` |
| `/log` | `C:\path\to\file.log` | Redirects operation log to a custom file path |

```bash
AMPartAssist.exe /clone SrcDrive:1,E:1 /preos /reboot /log C:\logs\migrate.log
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Operation completed successfully |
| 1 | Invalid argument or unsupported operation |
| 2 | Permission denied (run as administrator) |
| 3 | Target volume locked; use PreOS mode |
| 10 | PreOS scheduled, operation pending after reboot |

## Troubleshooting

### System volume resize fails with "partition in use"

Windows blocks direct modification of the C: drive or any volume hosting the page file or hibernation file while hot mode is active.

1. Save all work and close applications referencing the target drive.
2. Disable hibernation temporarily: `powercfg /h off` from an elevated prompt.
3. In the console, right-click the C: drive and choose PreOS mode instead of hot mode.
4. Confirm the reboot prompt and let PreOS complete before signing back in.
5. Re-enable hibernation with `powercfg /h on` once the resize finishes.

### MBR to GPT conversion reports "UEFI boot required"

Conversion blocks when the firmware is booting in Legacy/CSM mode; GPT system disks require UEFI.

1. Verify boot mode with `msinfo32` and check "BIOS Mode" on the System Summary page.
2. Enter firmware setup and set Boot Mode to UEFI, then disable CSM if present.
3. Confirm the disk is not part of a dynamic or Storage Spaces pool.
4. Relaunch the conversion from PreOS so the system disk unlocks cleanly.

### Clone completes but the target SSD will not boot

The cloned drive boots to a UEFI shell or firmware menu when the boot configuration was not rewritten.

1. Boot the source machine and open the PreOS or recovery media.
2. Run the clone again, this time selecting the "Edit boot configuration" option.
3. After cloning, disconnect the source drive physically and boot the target alone.
4. If the boot entry is stale, use `bcdboot E:\Windows /s S: /f UEFI` from WinRE.

### PreOS reboot loops back into Windows without applying

The PreOS boot entry is not being selected by firmware, often because Secure Boot or Fast Startup interferes.

1. Disable Fast Startup in Control Panel > Power Options > Choose what the power button does.
2. If Secure Boot is enabled, either disable it temporarily or sign the PreOS image as trusted.
3. Verify the PreOS boot entry appears in `msconfig` under the Boot tab.
4. Manually select the PreOS entry at the firmware boot menu on the next restart.

## FAQ

### Can Aomei Partition Assistant Pro 10 convert a dynamic disk back to basic?

Yes, the Pro tier includes dynamic-to-basic conversion for disks containing simple or spanned volumes. Mirrored or striped dynamic disks must be broken first, and the conversion clears volume-specific metadata, so back up data before running it.

### Does the Pro license cover one machine or multiple?

A single Pro 10 license activates on one physical machine. Volume and technician licenses are sold separately, and each license key is bound at first activation. Transferring to a new machine requires deactivation from the old one through the Settings > License panel.

### Can PreOS mode run on a machine without a display adapter driver?

PreOS boots a WinPE-like environment with a generic VGA driver, so a display is required at least for the initial operation schedule. Unattended fleet runs use the CLI `preos` flag with `silent` and do not require an interactive display after scheduling.

## Notes

Aomei Partition Assistant Pro 10 is a commercial product of Aomei Technology. Windows, WinPE, and related marks are trademarks of Microsoft Corporation. Screen layouts, default paths, and CLI flags may change between minor builds; verify against the release notes bundled with your installer.