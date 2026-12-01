# 10fetch

Small launchers for [Fastfetch](https://github.com/fastfetch-cli/fastfetch). The Linux/macOS launcher is written in Rust and can be run as `10fetch` or `10f` (`hifetch` remains as a compatibility alias). Windows 10/11 can use `hifetch 10.ps1`.

They use Fastfetch's automatic OS logo detection and show GPU, CPU, memory (RAM), uptime, OS, kernel, window manager (WM), and desktop environment (DE). They do not display IP addresses. The Bash `hf` helper lets you choose a logo with `hf logo <name>` and check for updates with `hf update`.

## Download

Clone the repository:

```sh
git -c init.defaultObjectFormat=sha256 clone https://github.com/minty-ruvox/10fetch.git
cd 10fetch
```

Or use **Code → Download ZIP** on the GitHub repository page.

## Install Fastfetch

Fastfetch is required. Install it with your OS package manager; use `sudo` or `doas` if needed. Building the Linux/macOS launcher requires Rust and Cargo 1.70 or later; install them with [rustup](https://rustup.rs/) or your OS package manager. The `hf update` command also requires `curl` or `wget` and `tar`.

### Linux distributions

| Distribution | Command |
| --- | --- |
| Debian 13+ / Ubuntu 25.04+ | `sudo apt install fastfetch` |
| Ubuntu 22.04+ | `sudo add-apt-repository ppa:zhangsongcui3371/fastfetch && sudo apt update && sudo apt install fastfetch` |
| Linux Mint / older Debian or Ubuntu | Download the matching `.deb` from the [Fastfetch releases](https://github.com/fastfetch-cli/fastfetch/releases/latest), then run `sudo apt install ./fastfetch-<architecture>.deb` |
| Arch Linux | `sudo pacman -S fastfetch` |
| Fedora | `sudo dnf install fastfetch` |
| Gentoo | `sudo emerge --ask app-misc/fastfetch` |
| Alpine | `sudo apk add --upgrade fastfetch` |
| openSUSE | `sudo zypper install fastfetch` |
| Void Linux | `sudo xbps-install fastfetch` |
| Solus | `sudo eopkg install fastfetch` |
| NixOS | Add `fastfetch` to `environment.systemPackages`, then run `sudo nixos-rebuild switch` |

For NixOS, the configuration entry is:

```nix
environment.systemPackages = with pkgs; [ fastfetch ];
```

For other Linux distributions, older Debian/Ubuntu releases, and Slackware, see Fastfetch's [official installation guide](https://github.com/fastfetch-cli/fastfetch#installation) or [release downloads](https://github.com/fastfetch-cli/fastfetch/releases/latest).

### macOS

```sh
brew install fastfetch
```

Or use MacPorts: `sudo port install fastfetch`.

### Windows

Install with WinGet, Scoop, or Chocolatey:

```powershell
winget install fastfetch
```

### BSD and Android

- FreeBSD: `pkg install fastfetch`
- NetBSD: `pkgin in fastfetch`
- OpenBSD: `pkg_add fastfetch` (snapshots only)
- Android (Termux): `pkg install fastfetch`

## Install 10fetch

On Linux or macOS, build and install the Rust launcher for your user:

```sh
mkdir -p "$HOME/.local/bin"
cargo install --path . --root "$HOME/.local" --force
ln -sf tenfetch "$HOME/.local/bin/10fetch"
ln -sf tenfetch "$HOME/.local/bin/10f"
ln -sf tenfetch "$HOME/.local/bin/hifetch"
install -m 755 hf "$HOME/.local/bin/hf"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
```

`10fetch` is the primary command; `10f` and `hifetch` are aliases. The `export` applies to the current terminal. Add it to your shell startup file if you want it in future terminals. For a system-wide install instead:

```sh
sudo install -d /usr/local/bin
sudo cargo install --path . --root /usr/local --force
sudo ln -sf tenfetch /usr/local/bin/10fetch
sudo ln -sf tenfetch /usr/local/bin/10f
sudo ln -sf tenfetch /usr/local/bin/hifetch
sudo install -m 755 hf /usr/local/bin/hf
```

If you are upgrading from the earlier Bash launcher, install Rust and Cargo, then run the Linux/macOS install commands above once. After that, `hf update` can update the Rust launcher.

On Windows 10/11, install the PowerShell launcher in your user bin directory:

```powershell
$bin = Join-Path $HOME 'bin'
New-Item -ItemType Directory -Force $bin | Out-Null
Copy-Item ".\hifetch 10.ps1" (Join-Path $bin 'hifetch.ps1') -Force
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
$pathEntries = @($userPath -split ';' | Where-Object { $_ })
if ($pathEntries -notcontains $bin) {
    [Environment]::SetEnvironmentVariable('Path', (($pathEntries + $bin) -join ';'), 'User')
}
$env:Path = "$bin;$env:Path"
```

The last line updates the current PowerShell session; future sessions get the saved user `PATH`.

## Run

After installing, run the launcher with:

```sh
10fetch
```

Or use the shorter alias:

```sh
10f
```

Choose a logo by name. `Windows 11` uses the included centered blue block artwork; other names use Fastfetch's built-in logos:

```sh
hf logo Windows 11
hf logo Fedora
```

Or use a custom logo file, such as the included Windows block artwork:

```sh
hf logo "./windows 11.sh"
```

On Windows PowerShell, run the installed script with:

```powershell
& "$HOME\bin\hifetch.ps1"
```

Add `--no-color` to a Rust launcher or `hf` command, for example `10fetch --no-color` or `hf logo Windows 11 --no-color`. In PowerShell, use `& "$HOME\bin\hifetch.ps1" -NoColor`. From the downloaded folder, run `cargo run -- --no-color` or `& ".\hifetch 10.ps1" -NoColor`.

## Update

After installing the Rust launcher and Bash `hf` helper, check GitHub for updates:

```sh
hf update
```

If an update is available, `hf` asks before downloading and compiling it with Cargo. Type `y` to update; pressing Enter or typing `n` cancels. Bump the package version in `Cargo.toml` when publishing a Rust launcher update.

For a system-wide install, run `hf update` with permission to write to the install directory.

## Logo customization

Fastfetch selects a logo automatically based on the OS. Run `hf logo <name>` to select a logo, or `hf logo <path>` to display a custom logo file. Windows 11 selects the included centered blue block artwork embedded in the Rust binary; other names select a Fastfetch built-in logo. See available built-in names with:

```sh
fastfetch --list-logos
```

## License

Project files are covered by [LICENSE](LICENSE). The Fastfetch logo artwork notice is in [FASTFETCH-LOGO-LICENSE](FASTFETCH-LOGO-LICENSE).
