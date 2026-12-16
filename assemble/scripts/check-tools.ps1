Set-StrictMode -Version Latest
$ErrorActionPreference = 'Continue'

$failures = 0

function Report-Check {
  param(
    [string]$Name,
    [string]$Status,
    [string]$Detail
  )
  Write-Output ("{0}: {1} {2}" -f $Name, $Status, $Detail)
  if ($Status -ne 'FOUND' -and $Status -ne 'NOT APPLICABLE') {
    $script:failures++
  }
}

$gitCommand = Get-Command git -ErrorAction SilentlyContinue
if ($gitCommand) {
  $gitVersion = (& git --version 2>&1 | Out-String).Trim()
  Report-Check 'Git' 'FOUND' $gitVersion
} else {
  Report-Check 'Git' 'MISSING' 'Install Git before continuing.'
}

$nodeCommand = Get-Command node -ErrorAction SilentlyContinue
if ($nodeCommand) {
  $nodeVersion = (& node --version 2>&1 | Out-String).Trim()
  $major = ''
  if ($nodeVersion -match '^v(\d+)\.') {
    $major = $Matches[1]
  }
  if ($major -in @('22', '24', '26')) {
    Report-Check 'Node.js' 'FOUND' "$nodeVersion (LTS)"
  } else {
    Report-Check 'Node.js' 'NOT LTS' "$nodeVersion (expected LTS major 22, 24 or 26)"
  }
} else {
  Report-Check 'Node.js' 'MISSING' 'Install Node.js LTS with npm.'
}

$npmCommand = Get-Command npm -ErrorAction SilentlyContinue
if ($npmCommand) {
  $npmVersion = (& npm --version 2>&1 | Out-String).Trim()
  Report-Check 'npm' 'FOUND' $npmVersion
} else {
  Report-Check 'npm' 'MISSING' 'npm ships with Node.js LTS.'
}

$rustupCommand = Get-Command rustup -ErrorAction SilentlyContinue
$rustcCommand = Get-Command rustc -ErrorAction SilentlyContinue
$cargoCommand = Get-Command cargo -ErrorAction SilentlyContinue
if ($rustupCommand -and $rustcCommand -and $cargoCommand) {
  $rustupVersion = (& rustup --version 2>$null | Out-String).Trim()
  $rustcVersion = (& rustc --version 2>&1 | Out-String).Trim()
  $cargoVersion = (& cargo --version 2>&1 | Out-String).Trim()
  $activeToolchain = (& rustup show active-toolchain 2>&1 | Out-String).Trim()
  $minimumMet = $false
  if ($rustcVersion -match 'rustc (\d+)\.(\d+)\.(\d+)') {
    $rustMajor = [int]$Matches[1]
    $rustMinor = [int]$Matches[2]
    $minimumMet = ($rustMajor -gt 1) -or ($rustMajor -eq 1 -and $rustMinor -ge 90)
  }
  $detail = "$rustcVersion | $cargoVersion | $rustupVersion | active: $activeToolchain"
  if ($minimumMet) {
    Report-Check 'Rust stable' 'FOUND' $detail
  } else {
    Report-Check 'Rust stable' 'BELOW 1.90' $detail
  }
} else {
  Report-Check 'Rust stable' 'MISSING' 'Install Rust stable 1.90+ through rustup with the MSVC host triple on Windows.'
}

$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (Test-Path -LiteralPath $vswhere) {
  $buildTools = (& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationVersion 2>&1 | Out-String).Trim()
  if ([string]::IsNullOrWhiteSpace($buildTools)) {
    Report-Check 'Microsoft C++ Build Tools' 'MISSING' 'Install Desktop development with C++.'
  } else {
    Report-Check 'Microsoft C++ Build Tools' 'FOUND' $buildTools
  }
} else {
  Report-Check 'Microsoft C++ Build Tools' 'MISSING' 'Install the build tools installer, then select Desktop development with C++.'
}

$webviewKeys = @(
  'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
  'HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
  'HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
)
$webviewVersion = ''
foreach ($key in $webviewKeys) {
  $item = Get-ItemProperty -Path $key -Name pv -ErrorAction SilentlyContinue
  if ($item -and $item.pv -and $item.pv -ne '0.0.0.0') {
    $webviewVersion = [string]$item.pv
    break
  }
}
if ($webviewVersion) {
  Report-Check 'WebView2' 'FOUND' $webviewVersion
} else {
  Report-Check 'WebView2' 'MISSING' 'Install the WebView2 Evergreen Runtime from Microsoft.'
}

$unameCommand = Get-Command uname -ErrorAction SilentlyContinue
$isMacOS = $false
if ($unameCommand) {
  $unameValue = (& uname -s 2>&1 | Out-String).Trim()
  $isMacOS = ($unameValue -eq 'Darwin')
}
if ($isMacOS) {
  $xcodeCommand = Get-Command xcode-select -ErrorAction SilentlyContinue
  if ($xcodeCommand) {
    $xcodePath = (& xcode-select -p 2>&1 | Out-String).Trim()
    Report-Check 'Xcode Command Line Tools' 'FOUND' $xcodePath
  } else {
    Report-Check 'Xcode Command Line Tools' 'MISSING' 'Run xcode-select --install.'
  }
} else {
  Report-Check 'Xcode Command Line Tools' 'NOT APPLICABLE' 'This check runs only on macOS.'
}

if ($failures -gt 0) {
  Write-Output "RESULT: FAIL ($failures failed checks)"
  exit 1
}

Write-Output 'RESULT: PASS (all required checks found)'
exit 0
