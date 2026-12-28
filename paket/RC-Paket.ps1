#requires -Version 5.1
# Gemeinsame, rein lokale Pruef- und Paketfunktionen fuer HBI-REL-001.
function Invoke-RcGit {
    $out = & git --no-optional-locks @args
    if ($LASTEXITCODE -ne 0) { throw "Git-Fehler ($LASTEXITCODE) $args" }
    return $out
}
function Get-RcHash([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}
function Write-RcText([string]$Path, [string[]]$Lines) {
    [IO.File]::WriteAllText($Path, (($Lines -join "`n") + "`n"), [Text.UTF8Encoding]::new($false))
}
function Get-RcSource([string]$ExpectedTree) {
    $base = 'ce80f71bcef962fa07be1a4f681f8f8ec321da26'
    if ($ExpectedTree -cnotmatch '^[0-9a-f]{40}$') { throw 'Tree aus TREE.txt fehlt oder ist ungueltig.' }
    foreach ($var in 'GIT_DIR','GIT_INDEX_FILE','GIT_WORK_TREE','RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS','RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER') {
        if ([Environment]::GetEnvironmentVariable($var)) { throw "Umgebungsvariable $var beeinflusst den Build." }
    }
    if ((Invoke-RcGit rev-parse --show-prefix) -or (Invoke-RcGit symbolic-ref --quiet --short HEAD) -cne 'release/v0.2.0-rc.1') { throw 'Release-Branch im Projektstamm erforderlich.' }
    $rev = Invoke-RcGit rev-parse --verify HEAD
    $state = 'Index auf Ausgangscommit'
    if ($rev -cne $base) {
        if ((Invoke-RcGit rev-parse 'HEAD^{tree}') -cne $ExpectedTree -or (Invoke-RcGit show -s '--format=%P' HEAD) -cne $base) { throw 'Kein direkter, unveraenderter RC-Commit.' }
        $state = 'Sauberer lokaler RC-Commit'
    }
    foreach ($s in 'MERGE_HEAD','CHERRY_PICK_HEAD','REVERT_HEAD','rebase-apply','rebase-merge','sequencer','BISECT_START','index.lock') {
        if (Test-Path -LiteralPath (Invoke-RcGit rev-parse --git-path $s)) { throw "Offener Git-Vorgang $s" }
    }
    if ((Invoke-RcGit ls-files --unmerged) -or (Invoke-RcGit ls-files --others --exclude-standard) -or ((Invoke-RcGit ls-files -v) -cmatch '^([a-z]|S) ')) { throw 'Fremde, verdeckte oder konfliktbehaftete Dateien.' }
    Invoke-RcGit diff --quiet --no-ext-diff --exit-code --
    $tree = Invoke-RcGit write-tree
    if ($tree -cne $ExpectedTree) { throw "Abweichender Index $tree" }
    Invoke-RcGit diff --quiet --exit-code --cached $base -- src assets build.rs pilots.rs .cargo .github studio paket/symbol.ico
    $pilots = @(Get-ChildItem -LiteralPath 'assets/pilots' -Force)
    if ($pilots.Count -ne 30) { throw 'Unerwartete Eintraege im Portraetordner.' }
    foreach ($i in 1..30) {
        $path = 'assets/pilots/Pilot_{0:D2}.png' -f $i
        if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "Fehlt $path" }
    }
    $toml = Get-Content -Raw -LiteralPath Cargo.toml
    $lock = Get-Content -Raw -LiteralPath Cargo.lock
    if ($toml -notmatch '(?m)^\[package\]\r?\nname = "jetblade"\r?\nversion = "0\.2\.0-rc\.1"\r?$' -or
        $lock -notmatch '(?m)^name = "jetblade"\r?\nversion = "0\.2\.0-rc\.1"\r?$') { throw 'Falsche Cargo-Version.' }
    if ((Get-Content -Raw -LiteralPath .cargo/config.toml) -notmatch 'target-feature=\+crt-static') { throw 'Statisches MSVC-CRT fehlt.' }
    return [PSCustomObject]@{Commit=$rev; Tree=$tree; Status=$state; Lock=(Get-RcHash 'Cargo.lock')}
}
function Test-RcBinary([string]$Path, [string]$Commit) {
    # PE32+ per Dateizugriff. Kein Laden oder Ausfuehren einzelner DLLs.
    $bytes = [IO.File]::ReadAllBytes($Path)
    function Read-RcU32([int]$At) { return [BitConverter]::ToUInt32($bytes,$At) }
    function Read-RcU16([int]$At) { return [BitConverter]::ToUInt16($bytes,$At) }
    $pe = Read-RcU32 60
    $opt = $pe+24
    if ((Read-RcU16 0) -ne 0x5a4d -or (Read-RcU32 $pe) -ne 0x4550 -or (Read-RcU16 ($pe+4)) -ne 0x8664 -or (Read-RcU16 $opt) -ne 0x20b -or (Read-RcU16 ($opt+68)) -ne 2) { throw 'Keine x64-Windows-GUI-Datei.' }
    $sections = $opt + (Read-RcU16 ($pe+20))
    $count = Read-RcU16 ($pe+6)
    function Convert-RcOffset([uint32]$Address) {
        for ($i=0; $i -lt $count; $i++) {
            $s=$sections+40*$i
            $va=Read-RcU32 ($s+12)
            if ($Address -ge $va -and ($Address-$va) -lt (Read-RcU32 ($s+16))) {
                return ((Read-RcU32 ($s+20)) + ($Address-$va))
            }
        }
        throw 'Ungueltige Importadresse.'
    }
    $names=@()
    foreach ($id in 1,13) {
        $rva=Read-RcU32 ($opt+112+8*$id)
        if (!$rva) { continue }
        $pos=Convert-RcOffset $rva
        $stride=20; $field=12
        if ($id -eq 13) { $stride=32; $field=4 }
        for ($j=0; $j -lt 512; $j++) {
            $addr=Read-RcU32 ($pos+$field)
            if (!$addr) { break }
            $at=Convert-RcOffset $addr
            $end=[Array]::IndexOf($bytes,[byte]0,[int]$at)
            if ($end -le $at -or $end-$at -gt 255) { throw 'Ungueltiger DLL-Name.' }
            $name=[Text.Encoding]::ASCII.GetString($bytes,$at,($end-$at)).ToLowerInvariant()
            $names+=$name
            $pos+=$stride
        }
        if ($j -eq 512) { throw 'Importliste nicht abgeschlossen.' }
    }
    if (!$names.Count) { throw 'Keine PE-Importe gefunden.' }
    $system='^(api-ms-win-[a-z0-9-]+|ext-ms-win-[a-z0-9-]+|advapi32|avrt|bcrypt|bcryptprimitives|cfgmgr32|combase|comctl32|comdlg32|crypt32|d3d11|dbghelp|dinput8|dwmapi|dxgi|gdi32|hid|imm32|iphlpapi|kernel32|kernelbase|mmdevapi|msvcrt|ntdll|ole32|oleaut32|opengl32|powrprof|propsys|psapi|rpcrt4|secur32|setupapi|shcore|shell32|shlwapi|user32|userenv|uxtheme|version|winmm|winspool|wintrust|ws2_32|wtsapi32|xinput1_4)\.dll$'
    foreach ($name in $names) {
        if ($name -notmatch $system -or $name -like 'api-ms-win-crt-*') { throw "Zusaetzlicher DLL-Import. Manuelle Pruefung erforderlich: $name" }
    }
    $mark='v0.2.0-rc.1 '+[char]0xB7+' '+$Commit.Substring(0,7)
    $latin=[Text.Encoding]::GetEncoding(28591)
    $needle=$latin.GetString([Text.Encoding]::UTF8.GetBytes($mark))
    if (!$latin.GetString($bytes).Contains($needle)) { throw 'RC-Version oder Git-Kennung fehlt in EXE.' }
    return ($names | Sort-Object -Unique)
}
function Write-RcSums([string]$Folder) {
    $dest=Join-Path $Folder 'SHA256SUMS.txt'
    $lines=foreach ($f in (Get-ChildItem -LiteralPath $Folder -Force -File -Recurse | Sort-Object FullName)) {
        if ($f.FullName -ne $dest) {
            (Get-RcHash $f.FullName)+'  '+$f.FullName.Substring($Folder.Length+1).Replace('\','/')
        }
    }
    Write-RcText $dest $lines
}
function Test-RcSums([string]$Folder) {
    $manifest=Join-Path $Folder 'SHA256SUMS.txt'
    $lines=@(Get-Content -LiteralPath $manifest)
    if (@(Get-ChildItem -LiteralPath $Folder -File -Force -Recurse).Count -ne $lines.Count+1) { throw 'Dateianzahl im ZIP stimmt nicht.' }
    $seen=@{}
    foreach ($line in $lines) {
        if ($line -cnotmatch '^([0-9a-f]{64})  ([a-zA-Z0-9._/-]+)$') { throw 'Ungueltiger Pruefsummeneintrag.' }
        $hash=$Matches[1]; $rel=$Matches[2]
        if ($rel.StartsWith('/') -or $rel.Contains('..') -or $seen.ContainsKey($rel)) { throw "Ungueltiger Pfad $rel" }
        $seen[$rel]=1
        if ((Get-RcHash (Join-Path $Folder $rel)) -cne $hash) { throw "Falsche Pruefsumme $rel" }
    }
}
function Start-RcSmoke([string]$Exe,[string]$Scratch,[string]$View,[string]$Screenshot) {
    $si=[Diagnostics.ProcessStartInfo]::new()
    $si.FileName=$Exe
    $si.UseShellExecute=$false
    $si.WorkingDirectory=$Scratch
    $si.EnvironmentVariables['APPDATA']=$Scratch
    $si.EnvironmentVariables['LOCALAPPDATA']=$Scratch
    $si.EnvironmentVariables['PATH']=[Environment]::SystemDirectory+';'+$env:SystemRoot
    $si.Arguments='--screenshot "'+$Screenshot+'" --ansicht '+$View
    $proc=[Diagnostics.Process]::Start($si)
    try {
        if (!$proc.WaitForExit(120000)) { $proc.Kill(); $proc.WaitForExit(); throw "Zeitlimit beim Paketstart $View" }
        if ($proc.ExitCode -ne 0 -or !(Test-Path -LiteralPath $Screenshot -PathType Leaf)) { throw "Paketstart fehlgeschlagen: $View, Exit $($proc.ExitCode)" }
        $png=[IO.File]::ReadAllBytes($Screenshot)
        if ($png.Length -lt 1024 -or [BitConverter]::ToString($png,0,8) -ne '89-50-4E-47-0D-0A-1A-0A') { throw "Kein gueltiges Pruefbild $View" }
    } finally { $proc.Dispose() }
}

function New-RcPackage {
    param([string]$Repo,[string]$Exe,[string]$Output,[object]$Source,[string]$RustDoc,
          [string[]]$Toolchain,[string]$GnuNotices)
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $baseName='Jetblade-v0.2.0-rc.1-Windows-x64'
    $flavor='Windows x64 / MSVC / interne Abnahme'
    if ($GnuNotices) {
        $baseName+='-GNU-Pruefbau'
        $flavor='GNU-Crossbuild unter Linux / NICHT nativ ausgefuehrt / kein MSVC-Freigabebuild'
    }
    $dll=@(Test-RcBinary $Exe $Source.Commit)
    if (!$GnuNotices) {
        $vi=[Diagnostics.FileVersionInfo]::GetVersionInfo($Exe)
        if ($vi.ProductVersion -ne '0.2.0-rc.1' -or $vi.FileVersion -ne '0.2.0-rc.1') { throw 'Falsche Windows-Versionsressource.' }
    }
    $scratch=Join-Path ([IO.Path]::GetTempPath()) ('Jetblade-RC-'+[guid]::NewGuid().ToString('N'))
    if ($scratch.StartsWith($Repo+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)) { throw 'TEMP muss ausserhalb des Repositorys liegen.' }
    if (Test-Path -LiteralPath $Output) { throw 'Ausgabeordner existiert bereits.' }
    [void][IO.Directory]::CreateDirectory($scratch)
    try {
        $publish=Join-Path $scratch 'fertig'
        $dist=Join-Path $publish $baseName
        [void][IO.Directory]::CreateDirectory($dist)
        $keep=@('README.md','CHANGELOG.md','assets/brand/compact.png','assets/fonts/OFL.txt','assets/sound/HERKUNFT.txt',
                'docs/release/DRITTANBIETER.txt','docs/release/LIZENZEN.md','docs/release/KURZANLEITUNG.md',
                'docs/release/EINSCHRAENKUNGEN.md','docs/release/ABNAHME.md','docs/release/FEHLERMELDUNG.md')
        foreach ($shot in 'Titel','Menue','Rennen','Duell','Hangar','Auswahl') { $keep+="docs/rc1/$shot.png" }
        foreach ($rel in $keep) {
            $to=Join-Path $dist $rel
            [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($to))
            [IO.File]::Copy((Join-Path $Repo $rel),$to)
        }
        [IO.File]::Copy($Exe,(Join-Path $dist 'Jetblade.exe'))
        [IO.File]::Copy((Join-Path $RustDoc 'COPYRIGHT-library.html'),(Join-Path $dist 'docs/release/COPYRIGHT-library.html'))
        if ($GnuNotices) {
            foreach ($name in 'MinGW.txt','GCC.txt') {
                [IO.File]::Copy((Join-Path $GnuNotices $name),(Join-Path $dist "docs/release/$name"))
            }
        }
        $info=@('Jetblade v0.2.0-rc.1 | Racing Experience Update','Nur intern | Fl0wb0b & HWK',$flavor,
            "HEAD $($Source.Commit)","Git-Tree $($Source.Tree)",$Source.Status,
            "Cargo.lock SHA-256 $($Source.Lock)","Jetblade.exe SHA-256 $(Get-RcHash $Exe)",
            'Keine mitgelieferten DLLs. Direkte und verzoegerte PE-Importe:',($dll -join ', '))+$Toolchain
        Write-RcText (Join-Path $dist 'BUILD.txt') $info
        Write-RcSums $dist
        $zip=Join-Path $publish ($baseName+'.zip')
        [IO.Compression.ZipFile]::CreateFromDirectory($dist,$zip,[IO.Compression.CompressionLevel]::Optimal,$true)
        $unpack=Join-Path $scratch 'Entpackt mit Leerzeichen'
        [IO.Compression.ZipFile]::ExtractToDirectory($zip,$unpack)
        $copy=Join-Path $unpack $baseName
        if ((Get-RcHash (Join-Path $dist 'SHA256SUMS.txt')) -ne (Get-RcHash (Join-Path $copy 'SHA256SUMS.txt'))) { throw 'Pruefliste im ZIP abweichend.' }
        Test-RcSums $copy
        if (!$GnuNotices) {
            $work=Join-Path $scratch 'Leeres Arbeitsverzeichnis'
            [void][IO.Directory]::CreateDirectory($work)
            foreach ($view in 'titel','hauptmenue:1','rennen:3:12:8') {
                $photo=Join-Path $publish (($view.Replace(':','-'))+'.png')
                Start-RcSmoke (Join-Path $copy 'Jetblade.exe') $work $view $photo
            }
            Test-RcSums $copy
            Write-RcText (Join-Path $publish 'PAKETTEST.txt') @('MSVC-Paket entpackt und SHA-256 geprueft.','Titel, Hauptmenue und Rennen gestartet (Screenshot-Modus ohne Audio und Gamepads).','Pruefbilder visuell kontrollieren. Die manuelle Abnahme steht aus.')
        }
        $current=Get-RcSource $Source.Tree
        if ($current.Commit -cne $Source.Commit) { throw 'HEAD waehrend Paketierung geaendert.' }
        Write-RcText (Join-Path $publish ($baseName+'.sha256')) @((Get-RcHash $zip)+'  '+$baseName+'.zip')
        if (Test-Path -LiteralPath $Output) { throw 'Ausgabeordner zwischenzeitlich belegt.' }
        Copy-Item -LiteralPath $publish -Destination $Output -Recurse -ErrorAction Stop
        if ((Get-RcHash (Join-Path $Output ($baseName+'.zip'))) -ne (Get-RcHash $zip)) { throw 'ZIP-Kopie fehlerhaft.' }
        Test-RcSums (Join-Path $Output $baseName)
        Write-Output "Paket geprueft: $Output"
    } finally {
        if (Test-Path -LiteralPath $scratch) { Remove-Item -LiteralPath $scratch -Recurse -Force }
    }
}
