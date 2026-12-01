# hifetch

Small launchers for [Fastfetch](https://github.com/fastfetch-cli/fastfetch). The recommended scripts are `hifetch 10` for Bash and `hifetch 10.ps1` for Windows PowerShell 10/11.

They use Fastfetch's automatic OS logo detection and show GPU, CPU, memory (RAM), uptime, OS, kernel, window manager (WM), and desktop environment (DE). They do not display IP addresses. The Bash launcher also lets you choose a logo with `hf logo <name>` and check for updates with `hf update`.

## Download

Clone the repository:

```sh
git -c init.defaultObjectFormat=sha256 clone https://github.com/minty-ruvox/hifetch.git
cd hifetch
```

Or use **Code → Download ZIP** on the GitHub repository page.

## Install Fastfetch

Fastfetch is required. Install it with your OS package manager; use `sudo` or `doas` if needed. The `hf update` command also requires `curl` or `wget`.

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

## Install hifetch

On Linux or macOS, install the Bash launcher for your user:

```sh
mkdir -p "$HOME/.local/bin"
install -m 755 "hifetch 10" "$HOME/.local/bin/hifetch"
install -m 755 hf "$HOME/.local/bin/hf"
install -m 644 "windows 11.sh" "$HOME/.local/bin/windows 11.sh"
export PATH="$HOME/.local/bin:$PATH"
```

The `export` applies to the current terminal. Add it to your shell startup file if you want it in future terminals. For a system-wide install instead:

```sh
sudo install -d /usr/local/bin
sudo install -m 755 "hifetch 10" /usr/local/bin/hifetch
sudo install -m 755 hf /usr/local/bin/hf
sudo install -m 644 "windows 11.sh" "/usr/local/bin/windows 11.sh"
```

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

After installing the launcher, run it with:

```sh
hifetch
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

Add `--no-color` to a Bash command to disable colors, for example `hf logo "Windows 11" --no-color`. In PowerShell, use `& "$HOME\bin\hifetch.ps1" -NoColor`. If you are running the scripts from the downloaded folder instead, use `bash "hifetch 10" --no-color` or `& ".\hifetch 10.ps1" -NoColor`.

## Update

After installing the Bash launcher, check GitHub for newer `hf` and `hifetch` scripts:

```sh
hf update
```

If an update is available, `hf` asks before downloading and installing it. Type `y` to update; pressing Enter or typing `n` cancels. The install directory must be writable by your user.

## Logo customization

Fastfetch selects a logo automatically based on the OS. Run `hf logo <name>` to select a logo, or `hf logo <path>` to display a custom logo file. Windows 11 selects the included centered blue block artwork; other names select a Fastfetch built-in logo. See available built-in names with:

```sh
fastfetch --list-logos
```

## License

Project files are covered by [LICENSE](LICENSE). The Fastfetch logo artwork notice is in [FASTFETCH-LOGO-LICENSE](FASTFETCH-LOGO-LICENSE).
