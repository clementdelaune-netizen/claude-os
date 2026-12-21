# Verification et reparation de la cle Claude OS
$files = @(
  @('casper\filesystem.squashfs', 'c2688736937323cdbb5eba858b16c78cbadd5147b95c7f56ef46109824d67739'),
  @('casper\initrd', 'f9ecca0f5d751449db069f6bcc86d3c7f6795a017ab42c8d4af44bc427fadcf0'),
  @('casper\vmlinuz', 'f913bd9c704ac8a5fc7f06603d8edc5f93714e9ebadade2a846c4cb0beb410a3'),
  @('EFI\boot\bootx64.efi', '4c89145e958cf592a6f16552eadf112ef2c1c525e2435c2761e6a99fa88188b3'),
  @('EFI\boot\grubx64.efi', 'dc505a15c1bd97878eede212a052a1bfb2f610176a5401a3679877c536fdcd62'),
  @('EFI\boot\mmx64.efi', '5f9fc41db3dfe3b581fc20cae696af82c5ca21e96071ec9c4c28ee4a15f989d8'),
  @('EFI\boot\bootia32.efi', '6f87d5dfe38b1753e5645599a9a9e9d9d464a9b442388eaa48e8826f61220590'),
  @('boot\grub\grub.cfg', '8cfbd07a8b114b9fb116c24dad866b9e8734d7d0e8452ae4c02a6713b835670d'),
  @('boot\grub\fonts\unicode.pf2', '662eb86fc1ea89635e4bba8413590b79eb714ade5a2b5a5aa3dc5cf5f53a4463'),
  @('.disk\info', 'd08181731d3b10e76642fd1d0874842fefd04b1f657f652449573872e56e94bf'),
  @('casper\filesystem.size', '06223dc2d0cf070799e671f3f74cd44b5d23980f84b7dc65288804fd0a2e82f9')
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
