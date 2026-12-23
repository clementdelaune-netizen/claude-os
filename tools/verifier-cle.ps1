# Verification et reparation de la cle Claude OS (version 2)
# Chaque fichier abime est remplace par celui lu directement dans claude-os-v2.iso
$files = @(
  @('casper\vmlinuz', 'f913bd9c704ac8a5fc7f06603d8edc5f93714e9ebadade2a846c4cb0beb410a3', 1046352, 17369480),
  @('casper\initrd', 'f9ecca0f5d751449db069f6bcc86d3c7f6795a017ab42c8d4af44bc427fadcf0', 1003460, 87840913),
  @('EFI\boot\bootx64.efi', '4c89145e958cf592a6f16552eadf112ef2c1c525e2435c2761e6a99fa88188b3', 1058520, 966768),
  @('EFI\boot\grubx64.efi', 'dc505a15c1bd97878eede212a052a1bfb2f610176a5401a3679877c536fdcd62', 1058993, 2398088),
  @('EFI\boot\mmx64.efi', '5f9fc41db3dfe3b581fc20cae696af82c5ca21e96071ec9c4c28ee4a15f989d8', 1060164, 856280),
  @('EFI\boot\bootia32.efi', '6f87d5dfe38b1753e5645599a9a9e9d9d464a9b442388eaa48e8826f61220590', 1054834, 7548928),
  @('boot\grub\grub.cfg', 'a12cec41c1d6b830a77f39a3097ac2557eb90ade1a8f756f27d886caee54972f', 0, 1955, 'c2V0IGRlZmF1bHQ9MApzZXQgdGltZW91dD04CnNldCB0aW1lb3V0X3N0eWxlPW1lbnUKc2V0IGZvbnRvaz0iIgppZiBsb2FkZm9udCB1bmljb2RlIDsgdGhlbiBzZXQgZm9udG9rPTEgOyBmaQppZiBbIC16ICIkZm9udG9rIiBdIDsgdGhlbgogIGlmIGxvYWRmb250IC9ib290L2dydWIvZm9udHMvdW5pY29kZS5wZjIgOyB0aGVuIHNldCBmb250b2s9MSA7IGZpCmZpCmlmIFsgLW4gIiRmb250b2siIF0gOyB0aGVuCiAgaWYgWyAiJGdydWJfcGxhdGZvcm0iID0gInBjIiBdOyB0aGVuIGluc21vZCBhbGxfdmlkZW87IGVsc2UgaW5zbW9kIGVmaV9nb3A7IGZpCiAgaW5zbW9kIGdmeHRlcm0KICBzZXQgZ2Z4bW9kZT1hdXRvCiAgdGVybWluYWxfb3V0cHV0IGdmeHRlcm0KZmkKc2V0IG1lbnVfY29sb3Jfbm9ybWFsPWxpZ2h0LWdyYXkvYmxhY2sKc2V0IG1lbnVfY29sb3JfaGlnaGxpZ2h0PWJsYWNrL2xpZ2h0LXJlZApzZXQgY29sb3Jfbm9ybWFsPWxpZ2h0LWdyYXkvYmxhY2sKCiMgRMOpbWFycmUgbGUgc3lzdMOobWUgOyBlbiBjYXMgZCdlcnJldXIsIGxlIG1lc3NhZ2UgcmVzdGUgw6AgbCfDqWNyYW4gKHBvdXIgcG91dm9pciBsZSBwaG90b2dyYXBoaWVyKS4KZnVuY3Rpb24gY2xhdWRlX2ZhaWwgewogIGVjaG8gIiIKICBlY2hvICIgIEVSUkVVUiA6IENsYXVkZSBPUyBuJ2EgcGFzIHB1IHNlIGNoYXJnZXIuIgogIGVjaG8gIiAgUHJlbmRzIHVuZSBwaG90byBkZSBjZXQgw6ljcmFuIGV0IGVudm9pZS1sYSDDoCBDbGF1ZGUuIgogIGVjaG8gIiAgKFVuZSB0b3VjaGUgcG91ciByZXZlbmlyIGF1IG1lbnUuKSIKICBzbGVlcCAtLWludGVycnVwdGlibGUgNjAwCn0KZnVuY3Rpb24gY2xhdWRlX2Jvb3QgewogIGVjaG8gIkNoYXJnZW1lbnQgZGUgQ2xhdWRlIE9TLi4uIgogIGlmIGxpbnV4IC9jYXNwZXIvdm1saW51eiAkY2xhdWRlX2FyZ3M7IHRoZW4KICAgIGlmIGluaXRyZCAvY2FzcGVyL2luaXRyZDsgdGhlbgogICAgICBib290CiAgICBmaQogIGZpCiAgY2xhdWRlX2ZhaWwKfQoKbWVudWVudHJ5ICJFc3NheWVyIENsYXVkZSBPUyAobmUgbW9kaWZpZSByaWVuIHN1ciBsZSBQQykiIHsKICBzZXQgZ2Z4cGF5bG9hZD1rZWVwCiAgc2V0IGNsYXVkZV9hcmdzPSJib290PWNhc3BlciBxdWlldCBzcGxhc2ggLS0tIgogIGNsYXVkZV9ib290Cn0KbWVudWVudHJ5ICJJbnN0YWxsZXIgQ2xhdWRlIE9TIChlZmZhY2UgdG91dCBsZSBkaXNxdWUpIiB7CiAgc2V0IGdmeHBheWxvYWQ9a2VlcAogIHNldCBjbGF1ZGVfYXJncz0iYm9vdD1jYXNwZXIgdG9yYW0gaW50ZWxfaWRsZS5tYXhfY3N0YXRlPTEgcXVpZXQgc3BsYXNoIGNsYXVkZS1pbnN0YWxsIC0tLSIKICBjbGF1ZGVfYm9vdAp9Cm1lbnVlbnRyeSAiSW5zdGFsbGVyIENsYXVkZSBPUyAtIG1vZGUgZMOpdGFpbGzDqSAoYWZmaWNoZSBsZXMgbWVzc2FnZXMpIiB7CiAgc2V0IGdmeHBheWxvYWQ9a2VlcAogIHNldCBjbGF1ZGVfYXJncz0iYm9vdD1jYXNwZXIgdG9yYW0gaW50ZWxfaWRsZS5tYXhfY3N0YXRlPTEgY2xhdWRlLWluc3RhbGwgLS0tIgogIGNsYXVkZV9ib290Cn0KbWVudWVudHJ5ICJFc3NheWVyIENsYXVkZSBPUyAtIG1vZGUgZGUgc2Vjb3VycyAoc2kgbCfDqWNyYW4gcmVzdGUgbm9pcikiIHsKICBzZXQgY2xhdWRlX2FyZ3M9ImJvb3Q9Y2FzcGVyIG5vbW9kZXNldCBpbnRlbF9pZGxlLm1heF9jc3RhdGU9MSAtLS0iCiAgY2xhdWRlX2Jvb3QKfQptZW51ZW50cnkgIkVzc2F5ZXIgQ2xhdWRlIE9TIC0gbW9kZSBkw6l0YWlsbMOpIChhZmZpY2hlIGxlcyBtZXNzYWdlcykiIHsKICBzZXQgY2xhdWRlX2FyZ3M9ImJvb3Q9Y2FzcGVyIG5vbW9kZXNldCBpbnRlbF9pZGxlLm1heF9jc3RhdGU9MSBkZWJ1ZyAtLS0iCiAgY2xhdWRlX2Jvb3QKfQppZiBbICIkZ3J1Yl9wbGF0Zm9ybSIgPSAiZWZpIiBdOyB0aGVuCiAgbWVudWVudHJ5ICJSw6lnbGFnZXMgZHUgUEMgKFVFRkkpIiB7IGZ3c2V0dXAgfQpmaQo='),
  @('boot\grub\fonts\unicode.pf2', '662eb86fc1ea89635e4bba8413590b79eb714ade5a2b5a5aa3dc5cf5f53a4463', 217, 2411806),
  @('.disk\info', 'd08181731d3b10e76642fd1d0874842fefd04b1f657f652449573872e56e94bf', 216, 35),
  @('casper\filesystem.size', '06223dc2d0cf070799e671f3f74cd44b5d23980f84b7dc65288804fd0a2e82f9', 2513, 11)
)
$ISOSIZE = 2189191168
$LABEL = 'CLAUDEDATA'
function Say($t, $c = 'White') { Write-Host $t -ForegroundColor $c }
$sha = [System.Security.Cryptography.SHA256]::Create()
function HashOf($b) { ([BitConverter]::ToString($sha.ComputeHash($b)) -replace '-', '').ToLower() }

# la cle : disque non CD-ROM qui contient casper\vmlinuz
$key = $null
foreach ($v in Get-Volume) {
  if ($v.DriveLetter -and $v.DriveType -ne 'CD-ROM' -and $v.FileSystemLabel -ne $LABEL -and (Test-Path ("{0}:\casper\vmlinuz" -f $v.DriveLetter))) { $key = $v; break }
}
if (-not $key) { Say "Cle Claude OS introuvable. Branche-la et relance." Red; exit }
$K = "{0}:" -f $key.DriveLetter
Say ("Cle trouvee : {0}  (systeme de fichiers : {1})" -f $K, $key.FileSystem)
if ($key.FileSystem -notmatch 'FAT|NTFS') { Say "La cle est en lecture seule (mode DD). Refais-la avec Rufus en 'Mode Image ISO (recommande)'." Red; exit }

# l'ISO version 2 (lu directement, sans l'ouvrir comme un lecteur)
$isos = @()
foreach ($d in @("$env:USERPROFILE\Downloads", "$env:USERPROFILE\Desktop", "$env:USERPROFILE\Documents", $PSScriptRoot, (Split-Path $PSScriptRoot -Parent))) {
  if (Test-Path $d) { $isos += @(Get-ChildItem -Path $d -Filter *.iso -Recurse -Depth 2 -ErrorAction SilentlyContinue | Where-Object { $_.Length -eq $ISOSIZE } | ForEach-Object { $_.FullName }) }
}
$isos = @($isos | Select-Object -Unique | Sort-Object { if ($_ -match 'v2') { 0 } else { 1 } })
$cds = @()
foreach ($v in Get-Volume) { if ($v.DriveLetter -and $v.DriveType -eq 'CD-ROM' -and (Test-Path ("{0}:\casper\vmlinuz" -f $v.DriveLetter))) { $cds += ("{0}:" -f $v.DriveLetter) } }

function GoodCopy($f) {
  # renvoie les octets corrects du fichier, ou $null
  if ($f.Count -ge 5) { return ,[Convert]::FromBase64String($f[4]) }
  foreach ($iso in $isos) {
    try {
      $fs = [System.IO.File]::Open($iso, 'Open', 'Read', 'ReadWrite')
      $buf = New-Object byte[] $f[3]
      $fs.Position = [int64]$f[2] * 2048
      $got = 0; while ($got -lt $f[3]) { $r = $fs.Read($buf, $got, $f[3] - $got); if ($r -le 0) { break }; $got += $r }
      $fs.Close()
      if ($got -eq $f[3] -and (HashOf $buf) -eq $f[1]) { return ,$buf }
    } catch {}
  }
  foreach ($cd in $cds) {
    try { $buf = [System.IO.File]::ReadAllBytes((Join-Path $cd $f[0])); if ((HashOf $buf) -eq $f[1]) { return ,$buf } } catch {}
  }
  return $null
}

$junk = Join-Path $K "abime"
$bad = 0; $fixed = 0; $n = 0
Say ""
foreach ($f in $files) {
  $p = Join-Path $K $f[0]
  Write-Host -NoNewline ("Verification de {0} ... " -f $f[0])
  $ok = $false
  if (Test-Path $p) { $ok = ((Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash.ToLower() -eq $f[1]) }
  if ($ok) { Say "OK" Green; continue }
  $bad++
  Say "ABIME" Red
  $buf = GoodCopy $f
  if (-not $buf) { Say "   Je ne trouve pas claude-os-v2.iso (mets-le dans Telechargements) : pas de reparation." Yellow; continue }
  New-Item -ItemType Directory -Force -Path $junk | Out-Null
  for ($try = 1; $try -le 3; $try++) {
    $n++
    # l'ancien fichier garde les zones abimees de la cle : on le met de cote
    if (Test-Path $p) { Move-Item -LiteralPath $p -Destination (Join-Path $junk ("abime-{0}-{1}.bin" -f $n, (Get-Random))) -Force }
    New-Item -ItemType Directory -Force -Path (Split-Path $p -Parent) | Out-Null
    [System.IO.File]::WriteAllBytes($p, $buf)
    if ((Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash.ToLower() -eq $f[1]) { Say ("   Repare : {0}" -f $f[0]) Green; $fixed++; break }
  }
}

# si le systeme est deja sur le disque interne, la cle ne doit pas proposer le sien
$dv = Get-Volume | Where-Object { $_.FileSystemLabel -eq $LABEL } | Select-Object -First 1
$kf = Join-Path $K 'casper\filesystem.squashfs'
if ($dv -and $dv.DriveLetter -and (Test-Path ("{0}:\casper\filesystem.squashfs" -f $dv.DriveLetter)) -and (Test-Path $kf)) {
  $old = Join-Path $K 'casper\filesystem.squashfs.cle'
  if (Test-Path $old) { Move-Item -LiteralPath $old -Destination (Join-Path $junk ("ancien-{0}.bin" -f (Get-Random))) -Force }
  Rename-Item -LiteralPath $kf -NewName 'filesystem.squashfs.cle' -Force
  Say "Le gros fichier de la cle est mis de cote : Claude OS sera lu depuis le disque interne." Green
}
Say ""
if ($bad -eq 0) { Say "RESULTAT : TOUT EST OK. Tu peux demarrer sur la cle." Green }
elseif ($fixed -eq $bad) { Say "RESULTAT : TOUT EST REPARE. Tu peux demarrer sur la cle." Green }
else { Say "Il reste des fichiers abimes. Envoie une photo de cette fenetre a Claude." Red }
