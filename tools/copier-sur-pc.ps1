# Copie le gros fichier de Claude OS sur le disque interne du PC
# (contourne une cle USB qui se lit mal sous Linux)
$HASH = '0599d49595290dfd48f23c5595d7ed5ac7041cc99bfc6f87fab16f16225e7382'
$LABEL = 'CLAUDEDATA'
function Say($t, $c = 'White') { Write-Host $t -ForegroundColor $c }

# 1. la cle : disque non CD-ROM qui contient casper\vmlinuz
$key = $null
foreach ($v in Get-Volume) {
  if ($v.DriveLetter -and $v.DriveType -ne 'CD-ROM' -and $v.FileSystemLabel -ne $LABEL -and (Test-Path ("{0}:\casper\vmlinuz" -f $v.DriveLetter))) { $key = $v; break }
}
if (-not $key) { Say "Cle Claude OS introuvable. Branche-la et relance." Red; exit }
$K = "{0}:" -f $key.DriveLetter
Say ("Cle trouvee : {0}" -f $K)

# 2. la source du gros fichier : ISO ouvert, sinon ISO dans Telechargements, sinon la cle
$src = $null; $iso = $null; $mounted = $false
foreach ($v in Get-Volume) {
  if ($v.DriveLetter -and $v.DriveType -eq 'CD-ROM' -and (Test-Path ("{0}:\casper\filesystem.squashfs" -f $v.DriveLetter))) { $src = "{0}:" -f $v.DriveLetter }
}
if (-not $src) {
  $iso = @("$PSScriptRoot\claude-os.iso", "$env:USERPROFILE\Downloads\claude-os.iso") | Where-Object { Test-Path $_ } | Select-Object -First 1
  if ($iso) {
    try { $img = Mount-DiskImage -ImagePath $iso -PassThru -ErrorAction Stop; Start-Sleep 2; $src = "{0}:" -f ($img | Get-Volume).DriveLetter; $mounted = $true } catch { $src = $null }
  }
}
if (-not $src) {
  $p = Join-Path $K 'casper\filesystem.squashfs'
  if (Test-Path $p) { $src = $K } else { Say "Je ne trouve pas le fichier systeme (ni ISO, ni sur la cle)." Red; exit }
}
Say ("Source du fichier systeme : {0}" -f $src)

# 3. la partition CLAUDEDATA sur le disque interne (creee si besoin, 3 Go pris sur C:)
$dv = Get-Volume | Where-Object { $_.FileSystemLabel -eq $LABEL } | Select-Object -First 1
if (-not $dv) {
  Say "Je prends 3 Go sur le disque C: pour Claude OS (Windows et tes fichiers restent)..." Yellow
  $c = Get-Partition -DriveLetter C
  $sup = Get-PartitionSupportedSize -DriveLetter C
  $new = $c.Size - 3GB
  if ($new -lt $sup.SizeMin) {
    $need = [math]::Ceiling(($sup.SizeMin - $new) / 1GB)
    Say ("Pas assez de place sur C:. Libere environ {0} Go (supprime des fichiers, vide la corbeille) puis relance." -f $need) Red; exit
  }
  try {
    Resize-Partition -DriveLetter C -Size $new -ErrorAction Stop
    $np = New-Partition -DiskNumber $c.DiskNumber -UseMaximumSize -AssignDriveLetter -ErrorAction Stop
    Start-Sleep 3
    $dv = Format-Volume -Partition $np -FileSystem FAT32 -NewFileSystemLabel $LABEL -Confirm:$false -ErrorAction Stop
  } catch {
    Say ("Erreur en creant la partition : {0}" -f $_.Exception.Message) Red
    Say "Prends une photo de cette fenetre et envoie-la a Claude." Yellow; exit
  }
}
$dv = Get-Volume | Where-Object { $_.FileSystemLabel -eq $LABEL } | Select-Object -First 1
if (-not $dv.DriveLetter) {
  Get-Partition | Where-Object { (Get-Volume -Partition $_ -ErrorAction SilentlyContinue).FileSystemLabel -eq $LABEL } | Select-Object -First 1 | Add-PartitionAccessPath -AssignDriveLetter
  Start-Sleep 2
  $dv = Get-Volume | Where-Object { $_.FileSystemLabel -eq $LABEL } | Select-Object -First 1
}
$D = "{0}:" -f $dv.DriveLetter
Say ("Partition Claude OS sur le disque interne : {0}" -f $D) Green

# 4. copie + verification
New-Item -ItemType Directory -Force -Path "$D\casper", "$D\.disk" | Out-Null
$dst = "$D\casper\filesystem.squashfs"
$ok = $false
if (Test-Path $dst) { $ok = ((Get-FileHash -Algorithm SHA256 -LiteralPath $dst).Hash.ToLower() -eq $HASH) }
if (-not $ok) {
  Say "Copie du fichier systeme (2 Go, quelques minutes)..." Yellow
  Copy-Item -LiteralPath (Join-Path $src 'casper\filesystem.squashfs') -Destination $dst -Force
  Copy-Item -LiteralPath (Join-Path $src 'casper\filesystem.size') -Destination "$D\casper\" -Force -ErrorAction SilentlyContinue
  Copy-Item -Path (Join-Path $src '.disk\*') -Destination "$D\.disk\" -Force -ErrorAction SilentlyContinue
  Say "Verification de la copie..."
  $ok = ((Get-FileHash -Algorithm SHA256 -LiteralPath $dst).Hash.ToLower() -eq $HASH)
}
if ($mounted) { Dismount-DiskImage -ImagePath $iso | Out-Null }
if (-not $ok) { Say "La copie est abimee. Relance ce programme." Red; exit }
Say "Copie OK !" Green

# 5. sur la cle, on renomme le gros fichier pour que Linux prenne celui du disque interne
$kf = Join-Path $K 'casper\filesystem.squashfs'
if (Test-Path $kf) { Rename-Item -LiteralPath $kf -NewName 'filesystem.squashfs.cle' -Force }
Say ""
Say "TERMINE. Redemarre sur la cle comme d'habitude et choisis 'Essayer Claude OS'." Green
Say "Le systeme sera lu depuis le disque interne du PC." Green
