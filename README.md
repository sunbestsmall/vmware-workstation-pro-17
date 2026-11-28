<h1 align="center">Vmware Workstation Pro 17 - Desktop Virtualization Platform on Windows 10/11</h1>

<p align="center"><i>A type-2 hypervisor for running multiple x86 and ARM guest operating systems concurrently on a single Windows host. This page documents requirements, configuration paths, CLI flags, shortcuts and known issues for admins and power users operating Workstation Pro 17 on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3178c6?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Vmware Workstation Pro 17 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sunbestsmall.github.io/vmware-workstation-pro-17/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Workstation Pro 17 hosts virtual machines through VMware's hypervisor stack, with hardware acceleration delegated to Intel VT-x/EPT or AMD-V/RVI when available. It ships bundled CLI tools and a REST API for scripted lifecycle operations.

### What It Does

Runs guests side by side with configurable virtual hardware: up to 32 vCPUs, 128 GB guest RAM and 8 GB video memory per VM. Snapshot trees, clones (full and linked) and virtual networks (host-only, NAT, bridged, custom) cover testing and isolation workloads.

### Who It Is For

Developers validating builds across Windows, Linux and BSD images, QA engineers reproducing defects in disposable snapshots, and administrators rehearsing risky configuration changes before applying them to physical hosts.

### What Ships in the Build

The installer deploys `vmware.exe`, the `vmrun.exe` and `vmware-vdiskmanager.exe` CLI helpers, the `vmware-netcfg` virtual network editor, VMware Tools ISOs for supported guests, and the `vmrest` service for the REST API.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (1903+) | Windows 11 23H2 or later |
| CPU | 1.3 GHz, 2 cores, 64-bit with VT-x/AMD-V | 8 cores, VT-x/EPT or AMD-V/RVI enabled |
| RAM | 4 GB host | 16 GB or more (host + guests) |
| GPU or display | 1024x768, DirectX 11 capable | 1920x1080, GPU with 2 GB VRAM for 3D acceleration |
| Storage | 1.5 GB for install, 5 GB per guest | NVMe SSD, 60 GB+ free for VM disks and snapshots |
| Virtual hardware cap | 16 vCPUs, 64 GB guest RAM | 32 vCPUs, 128 GB guest RAM, 8 GB vRAM |

## Key Features

* **Snapshot Trees** , capture point-in-time states and branch or revert without touching the base disk.
* **Linked Clones** , spawn guests from a parent disk to save space during parallel test runs.
* **Virtual Network Editor** , define host-only, NAT and bridged segments with DHCP and port forwarding.
* **vmrun Automation** , start, stop, snapshot and run guest commands through a scriptable CLI.
* **REST API** , drive VM lifecycle over HTTP via the bundled vmrest service.
* **Encrypted VMs** , protect disks and configuration with AES-256 and require a passphrase at power-on.
* **3D Acceleration** , expose DirectX 11 and OpenGL 4.3 to guest workloads.
* **Shared Folders and Drag-Drop** , exchange files between host and guest without a network path.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\VMware\preferences.ini` | Per-user UI, hotkey and update preferences |
| `%APPDATA%\VMware\inventory.vmls` | Favorites and recent VM inventory |
| `%LOCALAPPDATA%\VMware\vmware.log` | Per-session host log for troubleshooting |
| `%PROGRAMDATA%\VMware\vmnetdhcp.conf` | DHCP scope definitions for virtual networks |
| `%PROGRAMDATA%\VMware\vmnetnat.conf` | NAT port forwarding and gateway rules |
| `%PROGRAMDATA%\VMware\Workstation\` | Global install state, license and Tools ISOs |

| Setting | Default | Notes |
|---------|---------|-------|
| `pref.vmplayer.fullscreenHotkey` | `CTRL+ALT+ENTER` | Fullscreen toggle; rebind if it collides with host apps |
| `pref.autoUpdate.enabled` | `TRUE` | Set `FALSE` on air-gapped or curated fleets |
| `pref.autoUpdate.channel` | `stable` | Switch to `beta` only for pre-release testing |
| `pref.telemetry.enabled` | `TRUE` | Disable to stop usage reporting |
| `pref.sharedFolder.enabled` | `TRUE` | Global default; per-VM override in `.vmx` |
| `pref.vmrest.enabled` | `FALSE` | Enable REST API on port 8697 |
| `pref.log.keep` | `10` | Rotated `vmware.log` count per VM |

## Backend Comparison

| Backend | Guest vCPU cap | Guest RAM cap | Snapshot support | Best for |
|---------|----------------|---------------|------------------|----------|
| Workstation Pro (native) | 32 | 128 GB | Yes, full trees | Maximum fidelity and hardware passthrough |
| Hyper-V backend | 32 | 128 GB | Yes, checkpoints | Coexistence with WSL2, Docker and VBS |
| VMware KVM backend | 16 | 64 GB | Yes | Nested virtualization experiments |
| Remote ESXi | Host-defined | Host-defined | Yes, server-side | Offloading heavy VMs to lab hardware |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Power on VM | `CTRL+B` |
| Power off VM | `CTRL+E` |
| Suspend VM | `CTRL+Z` |
| Reset VM | `CTRL+R` |
| Toggle fullscreen | `CTRL+ALT+ENTER` |
| Release input grab | `CTRL+ALT` |
| Take snapshot | `CTRL+M` |
| Revert to snapshot | `CTRL+SHIFT+M` |
| Open VM settings | `CTRL+D` |
| Send `CTRL+ALT+DEL` to guest | `CTRL+ALT+INSERT` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-T` | `ws` / `player` / `server` | Select the target VMware product |
| `-gu` | username | Guest credentials for in-guest commands |
| `-gp` | password | Guest credentials password |
| `start` | vmx path | Power on the specified VM |
| `stop` | vmx path `[soft\|hard]` | Shut down or power off the VM |
| `snapshot` | vmx path, snapname | Create a named snapshot |
| `runProgramInGuest` | vmx path, program | Execute a binary inside the running guest |
| `deleteVM` | vmx path | Remove the VM from disk |

```bash
vmrun -T ws -gu admin -gp secret start "C:\VMs\win11-test\win11-test.vmx"
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Success |
| `1` | Generic failure or invalid arguments |
| `2` | VM not found at specified path |
| `4` | Guest credentials rejected |
| `255` | Service unreachable (vmrest or hostd) |

## Troubleshooting

### VM fails to power on with "VT-x is not available"

Hypervisor conflict, usually Hyper-V, WSL2, VBS or Memory Integrity holding the virtualization extensions. 1. Open Windows Features and disable Hyper-V and Virtual Machine Platform if Workstation is the only hypervisor. 2. Disable Core Isolation > Memory Integrity in Windows Security. 3. Run `bcdedit /set hypervisorlaunchtype off` and reboot. 4. Verify with `systeminfo` that a hypervisor is no longer detected. 5. Alternatively switch Workstation to the Hyper-V compatibility backend under Edit > Preferences > Memory.

### Bridged networking shows no adapter

The VMnet0 bridge did not bind after a driver update or VPN install. 1. Open Virtual Network Editor as administrator. 2. Select VMnet0 and re-pick the physical adapter under "Bridged to". 3. Click Apply, then Autmatic Bridging to reset. 4. Restart the `VMware NAT Service` and `VMware DHCP Service`. 5. Reboot the guest and confirm an IP lease.

### Guest hangs on Ubuntu or modern Linux kernels

Known Spectre/Meltdown mitigation stalls on certain kernels. 1. Shut down the VM. 2. Edit the `.vmx` file and add `cpuid.7.edx = "0000:0000:0000:0000:0000:0000:0000:0000"`. 3. Power on and verify boot completes. 4. Update VMware Tools inside the guest. 5. Remove the workaround once the host is patched past the affected builds.

### "Cannot open the disk" after cloning or moving a VM

Disk UUID or lock mismatch from a copy operation. 1. Confirm no other process holds the `.lck` folder, delete stale locks. 2. Edit the `.vmx` and align `nvme0:0.fileName` or `scsi0:0.fileName` with the actual VMDK name. 3. Run `vmware-vdiskmanager -R "<disk>.vmdk"` to repair. 4. If the VM was copied from another host, choose "I Copied It" rather than "I Moved It". 5. Re-add the disk via VM Settings if it still fails.

## FAQ

### Can Workstation Pro 17 and Hyper-V run on the same host?

Yes, but only through the Hyper-V compatibility backend, which caps guest vCPUs at 32 and disables some nested features. Native VT-x passthrough requires Hyper-V, WSL2, VBS and Memory Integrity to be off.

### Does Workstation Pro 17 support ARM guests on x86 hosts?

No. ARM guest support is limited to Windows on ARM and Apple Silicon hosts running the ARM build. On x86 Windows hosts, only x86 and x86-64 guests run natively.

### How do I drive VMs from CI without the GUI?

Enable the REST API by setting `pref.vmrest.enabled = "TRUE"` in `preferences.ini`, start `vmrest.exe`, and call the documented endpoints on `https://localhost:8697/api`. Alternatively invoke `vmrun.exe` with `-T ws` from build scripts.

## Notes

VMware, Workstation and ESXi are trademarks of Broadcom Inc. and its subsidiaries. This page documents Workstation Pro 17 behavior on Windows 10/11 only; feature availability and file paths may shift in later releases. Refer to Broadcom's official documentation for authoritative guidance.