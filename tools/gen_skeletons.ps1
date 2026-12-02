<#
  Writes the freemode ped skeletons that cfx-lua-ls embeds for clip playback
  (crates/assets/data/skeletons.txt), read from a GTA V install with
  CodeWalker.Core, which is used here as a tool only (see CLAUDE.md: its source
  is not read).

  pwsh 7: pwsh tools/gen_skeletons.ps1 -CodeWalker <folder with CodeWalker.Core.dll> -Gta <GTA V folder>

  Output, one bone per line in skeleton order (a parent comes before its children):
    ped<TAB>name<TAB>tag<TAB>parent index<TAB>tx ty tz<TAB>qx qy qz qw
  ped is mp_m_freemode_01 or mp_f_freemode_01; the translation and rotation are
  the bone's rest pose relative to its parent.
#>
param(
    [Parameter(Mandatory)][string]$CodeWalker,
    [Parameter(Mandatory)][string]$Gta,
    [string]$Out = "$PSScriptRoot/../crates/assets/data/skeletons.txt"
)
$ErrorActionPreference = "Stop"
Add-Type -Path (Join-Path $CodeWalker "CodeWalker.Core.dll")

[CodeWalker.GameFiles.GTA5Keys]::LoadFromPath($Gta, $false, $null)
$rpf = [CodeWalker.GameFiles.RpfManager]::new()
$rpf.Init($Gta, $false, [Action[string]] { param($s) }, [Action[string]] { param($s) Write-Host "ERR $s" }, $false, $false)

$inv = [Globalization.CultureInfo]::InvariantCulture
$f = { param([float]$x) $x.ToString("R", $inv) }
$peds = @("mp_m_freemode_01", "mp_f_freemode_01")
$lines = [Collections.Generic.List[string]]::new()
foreach ($ped in $peds) {
    $entry = $null
    foreach ($file in $rpf.AllRpfs) {
        if (-not $file.AllEntries) { continue }
        foreach ($e in $file.AllEntries) {
            if ($e -is [CodeWalker.GameFiles.RpfFileEntry] -and $e.Name -eq "$ped.yft" -and $e.Path.ToLower().Contains("streamedpeds_mp.rpf\$ped")) {
                $entry = $e
            }
        }
    }
    if (-not $entry) { throw "$ped.yft not found" }
    $yft = $rpf.GetFile[CodeWalker.GameFiles.YftFile]($entry)
    $bones = $yft.Fragment.Drawable.Skeleton.Bones.Items
    foreach ($b in $bones) {
        $t = $b.Translation; $q = $b.Rotation
        $lines.Add(("{0}`t{1}`t{2}`t{3}`t{4} {5} {6}`t{7} {8} {9} {10}" -f $ped, $b.Name, $b.Tag, $b.ParentIndex,
            (& $f $t.X), (& $f $t.Y), (& $f $t.Z), (& $f $q.X), (& $f $q.Y), (& $f $q.Z), (& $f $q.W)))
    }
    Write-Host "$ped : $($bones.Count) bones"
}
[IO.File]::WriteAllText($Out, ($lines -join "`n") + "`n", [Text.UTF8Encoding]::new($false))
