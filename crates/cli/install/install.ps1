# Installs the codemod CLI into ~\.codemod\bin, where `codemod self-update`
# and the daily background update can replace it.
#
#   irm https://codemod.com/install.ps1 | iex
#   & ([scriptblock]::Create((irm https://codemod.com/install.ps1))) -Channel next
#   & ([scriptblock]::Create((irm https://codemod.com/install.ps1))) -Version 2.1.0
#
# Environment:
#   CODEMOD_HOME            install root (default ~\.codemod)
#   CODEMOD_NO_MODIFY_PATH  set to 1 to leave the user PATH alone
#   CODEMOD_RELEASES_URL    replaces https://github.com/codemod/codemod/releases/download
#                           (for testing against a local server)

param(
  [ValidateSet('stable', 'next', 'alpha')]
  [string]$Channel = 'stable',
  [string]$Version = '',
  [switch]$NoModifyPath
)

$ErrorActionPreference = 'Stop'
# Invoke-WebRequest's progress bar makes downloads far slower in Windows PowerShell.
$ProgressPreference = 'SilentlyContinue'

function Write-Step([string]$Message) {
  Write-Host "codemod: $Message"
}

function Install-Codemod {
  [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

  # Windows on Arm runs the x64 build.
  $arch = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
  if ($arch -ne 'AMD64' -and $arch -ne 'ARM64') {
    throw "No codemod build for $arch Windows."
  }
  $target = 'x86_64-pc-windows-msvc'

  $releases = if ($env:CODEMOD_RELEASES_URL) { $env:CODEMOD_RELEASES_URL } else { 'https://github.com/codemod/codemod/releases/download' }
  $releases = $releases.TrimEnd('/')
  $pinned = $Version -ne ''
  if ($pinned) {
    $Version = $Version.TrimStart('v')
    if ($Version -notmatch '^\d+\.\d+\.\d+') { throw "Not a version: $Version" }
    $manifestUrl = "$releases/codemod-cli%40$Version/manifest.json"
  } else {
    $manifestUrl = "$releases/codemod-cli-channels/$Channel.json"
  }

  $manifest = Invoke-RestMethod -Uri $manifestUrl -UseBasicParsing
  $releaseVersion = [string]$manifest.version
  if (-not $releaseVersion) { throw "$manifestUrl is not a codemod release manifest." }
  $asset = $manifest.targets.$target
  if (-not $asset) { throw "codemod $releaseVersion has no build for $target." }

  $codemodHome = if ($env:CODEMOD_HOME) { $env:CODEMOD_HOME } else { Join-Path $HOME '.codemod' }
  $binDir = Join-Path $codemodHome 'bin'
  $exe = Join-Path $binDir 'codemod.exe'
  New-Item -ItemType Directory -Force -Path $binDir | Out-Null

  $tmp = Join-Path ([IO.Path]::GetTempPath()) ("codemod-install-" + [Guid]::NewGuid())
  New-Item -ItemType Directory -Path $tmp | Out-Null
  try {
    Write-Step "installing codemod $releaseVersion ($target)"
    $download = Join-Path $tmp 'download'
    Invoke-WebRequest -Uri $asset.url -OutFile $download -UseBasicParsing
    $actual = (Get-FileHash -Algorithm SHA256 -Path $download).Hash.ToLowerInvariant()
    if ($actual -ne ([string]$asset.sha256).ToLowerInvariant()) {
      throw "Checksum mismatch for $($asset.url): expected $($asset.sha256), got $actual."
    }

    $binary = Join-Path $tmp 'codemod.exe'
    if ($asset.url -like '*.gz') {
      $in = [IO.File]::OpenRead($download)
      $out = [IO.File]::Create($binary)
      try {
        $gzip = New-Object IO.Compression.GZipStream($in, [IO.Compression.CompressionMode]::Decompress)
        $gzip.CopyTo($out)
      } finally {
        $out.Dispose()
        $in.Dispose()
      }
    } else {
      Move-Item -Path $download -Destination $binary
    }

    $env:CODEMOD_NO_AUTO_UPDATE = '1'
    $reported = (& $binary --version | Out-String).Trim()
    Remove-Item Env:\CODEMOD_NO_AUTO_UPDATE
    if ($LASTEXITCODE -ne 0) { throw "The downloaded codemod does not run on this machine: $reported" }
    if ($reported -notlike "*$releaseVersion*") {
      throw "The downloaded binary reports '$reported', not $releaseVersion."
    }

    # Copy next to the destination, then rename over it.
    $staged = Join-Path $binDir ".codemod-install-$PID.exe"
    Copy-Item -Path $binary -Destination $staged -Force
    if (Test-Path $exe) {
      Copy-Item -Path $exe -Destination (Join-Path $binDir 'codemod.old.exe') -Force
    }
    try {
      Move-Item -Path $staged -Destination $exe -Force
    } catch {
      Remove-Item -Path $staged -Force -ErrorAction SilentlyContinue
      throw "Could not replace $exe. Close any running codemod and try again. ($_)"
    }
  } finally {
    Remove-Item -Recurse -Force -Path $tmp -ErrorAction SilentlyContinue
  }

  $receipt = [ordered]@{
    method       = 'script'
    channel      = $Channel
    auto_update  = -not $pinned
    version      = $releaseVersion
    target       = $target
    installed_at = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  }
  # UTF-8 without a byte order mark, which Windows PowerShell's Set-Content would add.
  [IO.File]::WriteAllText((Join-Path $codemodHome 'install.json'), ($receipt | ConvertTo-Json), (New-Object Text.UTF8Encoding $false))
  Write-Step "installed $exe"

  if (-not $NoModifyPath -and $env:CODEMOD_NO_MODIFY_PATH -ne '1') {
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $entries = if ($userPath) { $userPath -split ';' } else { @() }
    if ($entries -notcontains $binDir) {
      [Environment]::SetEnvironmentVariable('Path', (@($binDir) + $entries | Where-Object { $_ }) -join ';', 'User')
      Write-Step "added $binDir to your user PATH; open a new terminal to use it"
    }
    if (($env:Path -split ';') -notcontains $binDir) {
      $env:Path = "$binDir;$env:Path"
    }
  }

  if ($pinned) {
    Write-Step 'automatic updates are off for this pinned version; run `codemod self-update` to resume them'
  } else {
    Write-Step "codemod updates itself on the $Channel channel (set CODEMOD_NO_AUTO_UPDATE=1 to stop)"
  }
}

Install-Codemod
