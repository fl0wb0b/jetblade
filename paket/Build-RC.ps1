#requires -Version 5.1
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-f]{40}$')][string]$ExpectedTree,
    [string]$OutputDirectory,
    [switch]$CheckOnly
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'RC-Paket.ps1')
$repoPath=(Get-Item -LiteralPath (Join-Path $PSScriptRoot '..')).FullName
if (!$OutputDirectory) { $OutputDirectory=Join-Path (Split-Path -Parent $repoPath) 'Jetblade-Ausgabe-rc.1' }
$outPath=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
if (Test-Path -LiteralPath $outPath) { throw 'Frischen, noch nicht existierenden Ausgabeordner angeben.' }
if ($outPath.StartsWith($repoPath+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)) { throw 'Ausgabe ausserhalb des Repositorys angeben.' }
$target='x86_64-pc-windows-msvc'
function Invoke-RcTool([string]$Command,[string[]]$Arguments) {
    $value=& $Command @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Command $Arguments fehlgeschlagen ($LASTEXITCODE)." }
    return $value
}
Push-Location -LiteralPath $repoPath
try {
    foreach ($cmd in 'git','rustc','cargo') { [void](Get-Command $cmd -CommandType Application -ErrorAction Stop) }
    $source=Get-RcSource $ExpectedTree
    Write-Output "Quelle OK. HEAD $($source.Commit) / Tree $($source.Tree)"
    if ($env:OS -ne 'Windows_NT' -or ![Environment]::Is64BitProcess -or $env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw 'Native x64-PowerShell auf Windows erforderlich.' }
    $rust=@(Invoke-RcTool rustc @('-vV'))
    if ($rust -notcontains "host: $target") { throw "Aktive Rust-MSVC-Toolchain $target erforderlich." }
    $sysroot=Invoke-RcTool rustc @('--print','sysroot')
    $rustDoc=Join-Path $sysroot 'share/doc/rust'
    if (!(Test-Path -LiteralPath (Join-Path $rustDoc 'COPYRIGHT-library.html') -PathType Leaf)) { throw 'Rust-Lizenzhinweise COPYRIGHT-library.html fehlen. Toolchain vervollstaendigen.' }
    foreach ($tool in 'link.exe','rc.exe','cl.exe') {
        $file=(Get-Command $tool -CommandType Application -ErrorAction Stop).Source
        if ($tool -eq 'link.exe' -and [Diagnostics.FileVersionInfo]::GetVersionInfo($file).CompanyName -notlike '*Microsoft*') { throw 'Kein MSVC-Linker im PATH. Developer PowerShell x64 nutzen.' }
    }
    $versions=$rust+@(Invoke-RcTool cargo @('--version'))+@(Invoke-RcTool git @('--version'))+@("PowerShell $($PSVersionTable.PSVersion)")
    foreach ($name in 'link.exe','cl.exe','rc.exe') {
        $versions+="$name "+[Diagnostics.FileVersionInfo]::GetVersionInfo((Get-Command $name -CommandType Application).Source).FileVersion
    }
    $meta=(Invoke-RcTool cargo @('metadata','--no-deps','--locked','--format-version','1') | Out-String | ConvertFrom-Json)
    if (@($meta.packages).Count -ne 1 -or $meta.packages[0].name -ne 'jetblade' -or $meta.packages[0].version -ne '0.2.0-rc.1') { throw 'Cargo-Metadaten abweichend.' }
    if ($CheckOnly) { Write-Output 'Werkzeuge und Stand OK. Kein Build gestartet.'; return }
    # Neuer Build-Ordner vermeidet veraltete Artefakte anderer Checkouts.
    $buildDir=Join-Path $repoPath ('target/hbi-rc-'+[guid]::NewGuid().ToString('N').Substring(0,8))
    $flags=@('--locked','--target',$target,'--target-dir',$buildDir)
    foreach ($step in 'check','test','test-release','build-release') {
        $parts=$step.Split('-')
        $parameters=@($parts[0])+$flags
        if ($parts.Length -gt 1) { $parameters+='--release' }
        Write-Output "cargo $parameters"
        Invoke-RcTool cargo $parameters
    }
    $exe=Join-Path $buildDir "$target/release/jetblade.exe"
    if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Release-EXE fehlt.' }
    New-RcPackage -Repo $repoPath -Exe $exe -Output $outPath -Source $source -RustDoc $rustDoc -Toolchain $versions
    Write-Output 'Nur intern. Pruefbilder und Abnahmecheckliste kontrollieren.'
} finally { Pop-Location }
