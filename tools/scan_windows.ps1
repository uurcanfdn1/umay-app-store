# Embedded into Umay Market EXE at compile time.
# Reads only valid Start Menu shortcuts and registered Microsoft Store apps.
# Tab-separated records: LNK <display name> <target filename>
# or APPX <display name> <package family name>.
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)

function SafeField([string]$value) {
    if ($null -eq $value) { return '' }
    return $value.Replace([char]13, ' ').Replace([char]10, ' ').Replace([char]9, ' ').Trim()
}

try {
    $shell = New-Object -ComObject WScript.Shell
    $roots = @(
        [Environment]::GetFolderPath('StartMenu'),
        [Environment]::GetFolderPath('CommonStartMenu')
    )
    foreach ($root in $roots) {
        $programs = Join-Path $root 'Programs'
        if (-not (Test-Path -LiteralPath $programs -PathType Container)) { continue }
        Get-ChildItem -LiteralPath $programs -Filter '*.lnk' -File -Recurse -ErrorAction SilentlyContinue | ForEach-Object {
            try {
                $shortcut = $shell.CreateShortcut($_.FullName)
                $target = [Environment]::ExpandEnvironmentVariables([string]$shortcut.TargetPath)
                if ([IO.Path]::GetExtension($target) -ine '.exe' -or -not [IO.File]::Exists($target)) { return }
                $label = SafeField $_.BaseName
                if ($label -match '(?i)^(uninstall|remove|help|support|readme|documentation)($|[ -])') { return }
                if ($label -ne '') {
                    [Console]::WriteLine([string]::Join([char]9, @('LNK', $label, (SafeField ([IO.Path]::GetFileNameWithoutExtension($target))))))
                }
            } catch { }
        }
    }
} catch { }

try {
    $packages = @(Get-AppxPackage -ErrorAction SilentlyContinue)
    $startApps = @(Get-StartApps -ErrorAction SilentlyContinue)
    foreach ($package in $packages) {
        $family = [string]$package.PackageFamilyName
        if (-not $family) { continue }
        $match = @($startApps | Where-Object { $_.AppID -like ("{0}!*" -f $family) } | Select-Object -First 1)
        $name = if ($match.Count -gt 0) { SafeField $match[0].Name } else { SafeField $package.Name }
        if ($name -ne '') {
            [Console]::WriteLine([string]::Join([char]9, @('APPX', $name, (SafeField $family))))
        }
    }
} catch { }
