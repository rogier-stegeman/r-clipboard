param(
    [switch]$Test,
    [switch]$Install
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot

try {
    # Locate Visual Studio with C++ build tools
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path $vswhere)) {
        throw "vswhere.exe not found. Install Visual Studio Build Tools with the C++ workload."
    }
    $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if (-not $vsPath) {
        throw "No Visual Studio installation with VC++ x64 build tools found."
    }
    $vcvars = Join-Path $vsPath "VC\Auxiliary\Build\vcvars64.bat"
    if (-not (Test-Path $vcvars)) {
        throw "vcvars64.bat not found at $vcvars"
    }

    # Locate native Windows Perl (required for bundled OpenSSL VC-WIN64A)
    $perlExe = $null
    $candidates = @(
        @($env:PERL, "C:\Strawberry\perl\bin\perl.exe") | Where-Object { $_ -and (Test-Path $_) }
    )

    if ($candidates.Count -gt 0) {
        $perlExe = $candidates[0]
    } else {
        $cmdPerl = Get-Command perl -ErrorAction SilentlyContinue
        if ($cmdPerl) {
            $arch = & $cmdPerl.Source -MConfig -e "print `$Config{archname}" 2>$null
            if ($arch -match "MSWin32") {
                $perlExe = $cmdPerl.Source
            }
        }
    }

    if (-not $perlExe) {
        throw "Native Windows Perl (MSWin32) not found. Install Strawberry Perl: winget install StrawberryPerl.StrawberryPerl"
    }

    $perlBin = Split-Path -Parent $perlExe
    Write-Host "Using VS:   $vsPath"
    Write-Host "Using Perl: $perlExe"

    # Append Perl bin before calling vcvars64 so MSVC cl.exe/link.exe/nmake.exe stay first on PATH
    $env:PATH = "$env:PATH;$perlBin"
    $env:PERL = $perlExe

    if (-not (Test-Path (Join-Path $repoRoot "node_modules"))) {
        Write-Host "Installing npm dependencies..."
        npm ci
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }

    $steps = @("call `"$vcvars`"")
    if ($Test) {
        $steps += "cd /d `"$repoRoot\src-tauri`""
        $steps += "cargo test --release"
        $steps += "cd /d `"$repoRoot`""
    }
    $steps += "npm run tauri build"

    cmd /c ($steps -join " && ")
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $nsis = Get-ChildItem (Join-Path $repoRoot "src-tauri\target\release\bundle\nsis\*-setup.exe") | Select-Object -First 1
    if ($Install) {
        if (-not $nsis) {
            throw "NSIS installer not found after build."
        }
        Write-Host "Stopping any running r-clipboard process..."
        Stop-Process -Name "r-clipboard" -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 300
        Write-Host "Installing $($nsis.FullName)..."
        $proc = Start-Process -FilePath $nsis.FullName -ArgumentList "/S" -Wait -PassThru
        if ($proc.ExitCode -ne 0) {
            throw "Installer failed with exit code $($proc.ExitCode)"
        }
        Write-Host "Installed successfully."
    } elseif ($nsis) {
        Write-Host "Installer built at: $($nsis.FullName)"
    }
} finally {
    Pop-Location
}
