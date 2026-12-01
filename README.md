# hifetch

Small launchers for [Fastfetch](https://github.com/fastfetch-cli/fastfetch). The recommended scripts are `hifetch 10` for Bash and `hifetch 10.ps1` for Windows PowerShell 10/11.

They use Fastfetch's automatic OS logo detection and show GPU, CPU, memory (RAM), uptime, OS, kernel, window manager (WM), and desktop environment (DE). They do not display IP addresses.

## Requirements

Install Fastfetch for your operating system and make sure `fastfetch` is available in `PATH`. Use the [Fastfetch installation instructions](https://github.com/fastfetch-cli/fastfetch#installation) or your distribution's package manager.

## Download

Clone the repository:

```sh
git -c init.defaultObjectFormat=sha256 clone https://github.com/minty-ruvox/hifetch.git
cd hifetch
```

Or use **Code → Download ZIP** on the GitHub repository page.

## Run

On Linux or another Bash environment:

```sh
bash "hifetch 10"
```

Disable colors when needed:

```sh
bash "hifetch 10" --no-color
```

On Windows 10 or 11, open PowerShell in the downloaded folder:

```powershell
& ".\hifetch 10.ps1"
```

Use `-NoColor` to disable colors:

```powershell
& ".\hifetch 10.ps1" -NoColor
```

## Logo customization

Fastfetch selects a logo automatically based on the OS. To choose another built-in logo, add `--logo`, followed by its name, to the Fastfetch arguments in the script. See available names with:

```sh
fastfetch --list-logos
```

## License

Project files are covered by [LICENSE](LICENSE). The Fastfetch logo artwork notice is in [FASTFETCH-LOGO-LICENSE](FASTFETCH-LOGO-LICENSE).
