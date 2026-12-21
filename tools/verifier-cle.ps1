# Verification et reparation de la cle Claude OS
$files = @(
  @('casper\filesystem.squashfs', '0599d49595290dfd48f23c5595d7ed5ac7041cc99bfc6f87fab16f16225e7382'),
  @('casper\initrd', '33d87d2f0f6fc489dc1de164934ca95c95437cb3061c9d6373c6be297528778d'),
  @('casper\vmlinuz', 'f913bd9c704ac8a5fc7f06603d8edc5f93714e9ebadade2a846c4cb0beb410a3'),
  @('EFI\boot\bootx64.efi', '4c89145e958cf592a6f16552eadf112ef2c1c525e2435c2761e6a99fa88188b3'),
  @('EFI\boot\grubx64.efi', 'dc505a15c1bd97878eede212a052a1bfb2f610176a5401a3679877c536fdcd62'),
  @('EFI\boot\mmx64.efi', '5f9fc41db3dfe3b581fc20cae696af82c5ca21e96071ec9c4c28ee4a15f989d8'),
  @('EFI\boot\bootia32.efi', '6f87d5dfe38b1753e5645599a9a9e9d9d464a9b442388eaa48e8826f61220590'),
  @('boot\grub\grub.cfg', '15c2b03fdd31f167396b851471b6b9fd244651e6704cf744d8a1dc8d8832847b'),
  @('boot\grub\fonts\unicode.pf2', '662eb86fc1ea89635e4bba8413590b79eb714ade5a2b5a5aa3dc5cf5f53a4463'),
  @('.disk\info', '1e2b9bb02b2867df5239df1cd68439da6c476ad86c00f3d3d63b5221e7df4c01'),
  @('casper\filesystem.size', '654a2254d6134019d068542908363f3582eeb487536e7ffc94e85884ba666c54')
)
function Say($t, $c = 'White') { Write-Host $t -ForegroundColor $c }

# la cle : disque amovible qui contient casper\vmlinuz
$key = $null
foreach ($v in Get-Volume) {
  if ($v.DriveLetter -and $v.DriveType -ne 'CD-ROM' -and (Test-Path ("{0}:\casper\vmlinuz" -f $v.DriveLetter))) { $key = $v; break }
}
if (-not $key) { Say "Cle Claude OS introuvable. Branche-la et relance." Red; exit }
$K = "{0}:" -f $key.DriveLetter
Say ("Cle trouvee : {0}  (systeme de fichiers : {1})" -f $K, $key.FileSystem)
Say ""

$bad = @()
foreach ($f in $files) {
  $p = Join-Path $K $f[0]
  Write-Host -NoNewline ("Verification de {0} ... " -f $f[0])
  if (-not (Test-Path $p)) { Say "ABSENT" Red; $bad += ,$f; continue }
  $h = (Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash.ToLower()
  if ($h -eq $f[1]) { Say "OK" Green } else { Say "ABIME" Red; $bad += ,$f }
}
Say ""
if ($bad.Count -eq 0) { Say "RESULTAT : TOUT EST OK. La cle est prete, tu peux demarrer dessus." Green; exit }

Say ("{0} fichier(s) abime(s) : je les repare." -f $bad.Count) Yellow
if ($key.FileSystem -notmatch 'FAT|NTFS') {
  Say "La cle est en lecture seule (ecrite en mode DD). Refais-la avec Rufus en choisissant 'Mode Image ISO (recommande)', puis relance ce test." Red; exit
}
# l'ISO d'origine : deja ouvert (double-clic) ou ouvert ici
$src = $null
foreach ($v in Get-Volume) {
  if ($v.DriveLetter -and $v.DriveType -eq 'CD-ROM' -and (Test-Path ("{0}:\casper\vmlinuz" -f $v.DriveLetter))) { $src = "{0}:" -f $v.DriveLetter }
}
$mounted = $false
if (-not $src) {
  $iso = @("$PSScriptRoot\claude-os.iso", "$env:USERPROFILE\Downloads\claude-os.iso") | Where-Object { Test-Path $_ } | Select-Object -First 1
  if (-not $iso) { Say "Fichier claude-os.iso introuvable (il doit etre dans Telechargements)." Red; exit }
  try { $img = Mount-DiskImage -ImagePath $iso -PassThru -ErrorAction Stop; $src = "{0}:" -f ($img | Get-Volume).DriveLetter; $mounted = $true }
  catch { Say "Je n'arrive pas a ouvrir claude-os.iso. Double-clique dessus (il s'ouvre comme un lecteur), puis relance ce test." Red; exit }
}
$junk = Join-Path $K "abime"
New-Item -ItemType Directory -Force -Path $junk | Out-Null
$n = 0
foreach ($f in $bad) {
  $p = Join-Path $K $f[0]
  $n++
  # l'ancien fichier garde les zones abimees de la cle : on le met de cote, on ne l'efface pas
  if (Test-Path $p) { Move-Item -LiteralPath $p -Destination (Join-Path $junk ("abime-{0}-{1}.bin" -f $n, (Get-Random))) -Force }
  Copy-Item -LiteralPath (Join-Path $src $f[0]) -Destination $p -Force
  $h = (Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash.ToLower()
  if ($h -eq $f[1]) { Say ("Repare : {0}" -f $f[0]) Green } else { Say ("Toujours abime : {0}" -f $f[0]) Red }
}
if ($mounted) { Dismount-DiskImage -ImagePath $iso | Out-Null }
Say ""
Say "Termine. Envoie une photo de cette fenetre a Claude." Yellow
