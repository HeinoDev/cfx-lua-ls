<#
  Writes the game's model and animation names that cfx-lua-ls embeds
  (crates/assets/data/*.deflate), read from a GTA V install with CodeWalker.Core,
  which is used here as a tool only (see CLAUDE.md: its source is not read).

  pwsh 7: pwsh tools/gen_game_names.ps1 -CodeWalker <folder with CodeWalker.Core.dll> -Gta <GTA V folder> [-Gen9]

  Run it once for Legacy and once for Enhanced (-Gen9) with the same -Out: each run
  adds to the lists already there, so the result is the union of both.

  Output (names lower case, sorted, one per line, raw deflate):
    models.deflate      model names: file names of .ydr / .yft (without the _hi LOD copies)
    archetypes.deflate  hash of every archetype in every .ytyp, 8 hex digits
                        (ytyp files keep archetype names as hashes only)
    anims.deflate       dict<TAB>clip:seconds<TAB>clip:seconds... per .ycd; a clip
                        named "*" marks a dict with clips known by hash only
    weapons.deflate     weapon, vehicle weapon, gadget, component, ammo and pickup
                        names (upper case): the <Name> items of the weapon, ammo,
                        pickup and loadout .meta files
#>
param(
    [Parameter(Mandatory)][string]$CodeWalker,
    [Parameter(Mandatory)][string]$Gta,
    [switch]$Gen9,
    [string]$Out = "$PSScriptRoot/../crates/assets/data"
)
$ErrorActionPreference = "Stop"
Add-Type -Path (Join-Path $CodeWalker "CodeWalker.Core.dll")
New-Item -ItemType Directory -Force $Out | Out-Null

function Read-List([string]$name) {
    $path = Join-Path $Out $name
    if (-not (Test-Path $path)) { return @() }
    $in = [IO.File]::OpenRead($path)
    try {
        $z = [IO.Compression.DeflateStream]::new($in, [IO.Compression.CompressionMode]::Decompress)
        $text = [IO.StreamReader]::new($z, [Text.UTF8Encoding]::new($false)).ReadToEnd()
    } finally { $in.Dispose() }
    return $text -split "`n" | Where-Object { $_ }
}

function Write-List([string]$name, [Collections.Generic.IEnumerable[string]]$lines) {
    $sorted = [Collections.Generic.List[string]]::new($lines)
    $sorted.Sort([StringComparer]::Ordinal)
    $out = [IO.File]::Create((Join-Path $Out $name))
    try {
        $z = [IO.Compression.DeflateStream]::new($out, [IO.Compression.CompressionLevel]::SmallestSize)
        $bytes = [Text.UTF8Encoding]::new($false).GetBytes(($sorted -join "`n") + "`n")
        $z.Write($bytes, 0, $bytes.Length)
        $z.Dispose()
    } finally { $out.Dispose() }
    Write-Host ("{0}: {1} lines" -f $name, $sorted.Count)
}

$models = [Collections.Generic.HashSet[string]]::new()
foreach ($m in Read-List "models.deflate") { [void]$models.Add($m) }
$archetypes = [Collections.Generic.HashSet[string]]::new()
foreach ($a in Read-List "archetypes.deflate") { [void]$archetypes.Add($a) }
# dict -> clip -> seconds
$anims = [Collections.Generic.Dictionary[string, Collections.Generic.Dictionary[string, string]]]::new()
foreach ($line in Read-List "anims.deflate") {
    $parts = $line -split "`t"
    $clips = [Collections.Generic.Dictionary[string, string]]::new()
    foreach ($c in $parts[1..($parts.Count - 1)]) {
        if (-not $c) { continue }
        $i = $c.LastIndexOf(':')
        $clips[$c.Substring(0, $i)] = $c.Substring($i + 1)
    }
    $anims[$parts[0]] = $clips
}

$weapons = [Collections.Generic.HashSet[string]]::new()
foreach ($w in Read-List "weapons.deflate") { [void]$weapons.Add($w) }
$weaponName = [regex]"<Name>\s*((?:WEAPON|VEHICLE_WEAPON|GADGET|COMPONENT|AMMO|PICKUP)_[A-Za-z0-9_]+)\s*</Name>"

$watch = [Diagnostics.Stopwatch]::StartNew()
[CodeWalker.GameFiles.GTA5Keys]::LoadFromPath($Gta, [bool]$Gen9, $null)
$rpf = [CodeWalker.GameFiles.RpfManager]::new()
$rpf.Init($Gta, [bool]$Gen9, [Action[string]] { param($s) }, [Action[string]] { param($s) Write-Host "ERR $s" }, $false, $false)
Write-Host ("{0} rpf files, {1}" -f $rpf.AllRpfs.Count, $watch.Elapsed)

$inv = [Globalization.CultureInfo]::InvariantCulture
$failed = 0
foreach ($file in $rpf.AllRpfs) {
    if (-not $file.AllEntries) { continue }
    foreach ($e in $file.AllEntries) {
        if ($e -isnot [CodeWalker.GameFiles.RpfFileEntry]) { continue }
        $lower = $e.Name.ToLowerInvariant()
        $ext = [IO.Path]::GetExtension($lower)
        $stem = [IO.Path]::GetFileNameWithoutExtension($lower)
        try {
            switch ($ext) {
                { $_ -in ".ydr", ".yft" } {
                    if (-not $stem.EndsWith("_hi")) { [void]$models.Add($stem) }
                }
                ".meta" {
                    if ($stem -match "weapon|pickup|ammo|loadout") {
                        $text = [Text.Encoding]::UTF8.GetString($e.File.ExtractFile($e))
                        foreach ($m in $weaponName.Matches($text)) { [void]$weapons.Add($m.Groups[1].Value.ToUpperInvariant()) }
                    }
                }
                ".ytyp" {
                    $ytyp = [CodeWalker.GameFiles.YtypFile]::new()
                    $ytyp.Load($e.File.ExtractFile($e), $e)
                    foreach ($a in $ytyp.AllArchetypes) {
                        [void]$archetypes.Add(([uint32]$a.Hash).ToString("x8"))
                    }
                }
                ".ycd" {
                    $ycd = [CodeWalker.GameFiles.YcdFile]::new()
                    $ycd.Load($e.File.ExtractFile($e), $e)
                    if (-not $anims.ContainsKey($stem)) {
                        $anims[$stem] = [Collections.Generic.Dictionary[string, string]]::new()
                    }
                    foreach ($entry in $ycd.ClipMap.Values) {
                        $clip = $entry.Clip
                        # A clip kept by its hash only: the dict's list is not complete
                        # ("*"), so no clip name can be called missing from it.
                        if (-not $clip -or -not $clip.ShortName) { $anims[$stem]["*"] = "0"; continue }
                        # One animation: its range over the rate. Several played together
                        # (body and face): the length the list declares, or the longest
                        # part when it declares 0.
                        $seconds = 0
                        if ($clip.PSObject.Properties["EndTime"]) {
                            $rate = if ($clip.Rate -gt 0) { $clip.Rate } else { 1.0 }
                            $seconds = ($clip.EndTime - $clip.StartTime) / $rate
                        } elseif ($clip.PSObject.Properties["Duration"]) {
                            $seconds = $clip.Duration
                            if ($seconds -le 0) {
                                foreach ($p in $clip.Animations) {
                                    $r = if ($p.Rate -gt 0) { $p.Rate } else { 1.0 }
                                    $seconds = [math]::Max($seconds, ($p.EndTime - $p.StartTime) / $r)
                                }
                            }
                        }
                        $anims[$stem][$clip.ShortName.ToLowerInvariant()] = ([math]::Round($seconds, 2)).ToString($inv)
                    }
                }
            }
        } catch {
            $failed++
        }
    }
}
Write-Host ("read in {0}, {1} files failed to load" -f $watch.Elapsed, $failed)

Write-List "models.deflate" $models
Write-List "archetypes.deflate" $archetypes
$lines = [Collections.Generic.List[string]]::new()
foreach ($kv in $anims.GetEnumerator()) {
    $clips = [Collections.Generic.List[string]]::new()
    foreach ($c in $kv.Value.GetEnumerator()) { $clips.Add($c.Key + ":" + $c.Value) }
    $clips.Sort([StringComparer]::Ordinal)
    $lines.Add($kv.Key + "`t" + ($clips -join "`t"))
}
Write-List "anims.deflate" $lines
Write-List "weapons.deflate" $weapons
