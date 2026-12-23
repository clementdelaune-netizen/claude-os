# Demarrer Claude OS sans la cle USB : tout est mis sur la partition CLAUDEDATA du disque interne,
# puis une entree "Claude OS" est ajoutee au menu de demarrage du PC (UEFI).
$files = @(
  @('casper\vmlinuz', 'f913bd9c704ac8a5fc7f06603d8edc5f93714e9ebadade2a846c4cb0beb410a3', 1046352, 17369480),
  @('casper\initrd', 'f9ecca0f5d751449db069f6bcc86d3c7f6795a017ab42c8d4af44bc427fadcf0', 1003460, 87840913),
  @('EFI\boot\bootx64.efi', '4c89145e958cf592a6f16552eadf112ef2c1c525e2435c2761e6a99fa88188b3', 1058520, 966768),
  @('EFI\boot\grubx64.efi', 'dc505a15c1bd97878eede212a052a1bfb2f610176a5401a3679877c536fdcd62', 1058993, 2398088),
  @('EFI\boot\mmx64.efi', '5f9fc41db3dfe3b581fc20cae696af82c5ca21e96071ec9c4c28ee4a15f989d8', 1060164, 856280),
  @('boot\grub\fonts\unicode.pf2', '662eb86fc1ea89635e4bba8413590b79eb714ade5a2b5a5aa3dc5cf5f53a4463', 217, 2411806),
  @('.disk\info', 'd08181731d3b10e76642fd1d0874842fefd04b1f657f652449573872e56e94bf', 216, 35),
  @('casper\filesystem.size', '06223dc2d0cf070799e671f3f74cd44b5d23980f84b7dc65288804fd0a2e82f9', 2513, 11),
  @('boot\grub\grub.cfg', 'a12cec41c1d6b830a77f39a3097ac2557eb90ade1a8f756f27d886caee54972f', 0, 1955, 'c2V0IGRlZmF1bHQ9MApzZXQgdGltZW91dD04CnNldCB0aW1lb3V0X3N0eWxlPW1lbnUKc2V0IGZvbnRvaz0iIgppZiBsb2FkZm9udCB1bmljb2RlIDsgdGhlbiBzZXQgZm9udG9rPTEgOyBmaQppZiBbIC16ICIkZm9udG9rIiBdIDsgdGhlbgogIGlmIGxvYWRmb250IC9ib290L2dydWIvZm9udHMvdW5pY29kZS5wZjIgOyB0aGVuIHNldCBmb250b2s9MSA7IGZpCmZpCmlmIFsgLW4gIiRmb250b2siIF0gOyB0aGVuCiAgaWYgWyAiJGdydWJfcGxhdGZvcm0iID0gInBjIiBdOyB0aGVuIGluc21vZCBhbGxfdmlkZW87IGVsc2UgaW5zbW9kIGVmaV9nb3A7IGZpCiAgaW5zbW9kIGdmeHRlcm0KICBzZXQgZ2Z4bW9kZT1hdXRvCiAgdGVybWluYWxfb3V0cHV0IGdmeHRlcm0KZmkKc2V0IG1lbnVfY29sb3Jfbm9ybWFsPWxpZ2h0LWdyYXkvYmxhY2sKc2V0IG1lbnVfY29sb3JfaGlnaGxpZ2h0PWJsYWNrL2xpZ2h0LXJlZApzZXQgY29sb3Jfbm9ybWFsPWxpZ2h0LWdyYXkvYmxhY2sKCiMgRMOpbWFycmUgbGUgc3lzdMOobWUgOyBlbiBjYXMgZCdlcnJldXIsIGxlIG1lc3NhZ2UgcmVzdGUgw6AgbCfDqWNyYW4gKHBvdXIgcG91dm9pciBsZSBwaG90b2dyYXBoaWVyKS4KZnVuY3Rpb24gY2xhdWRlX2ZhaWwgewogIGVjaG8gIiIKICBlY2hvICIgIEVSUkVVUiA6IENsYXVkZSBPUyBuJ2EgcGFzIHB1IHNlIGNoYXJnZXIuIgogIGVjaG8gIiAgUHJlbmRzIHVuZSBwaG90byBkZSBjZXQgw6ljcmFuIGV0IGVudm9pZS1sYSDDoCBDbGF1ZGUuIgogIGVjaG8gIiAgKFVuZSB0b3VjaGUgcG91ciByZXZlbmlyIGF1IG1lbnUuKSIKICBzbGVlcCAtLWludGVycnVwdGlibGUgNjAwCn0KZnVuY3Rpb24gY2xhdWRlX2Jvb3QgewogIGVjaG8gIkNoYXJnZW1lbnQgZGUgQ2xhdWRlIE9TLi4uIgogIGlmIGxpbnV4IC9jYXNwZXIvdm1saW51eiAkY2xhdWRlX2FyZ3M7IHRoZW4KICAgIGlmIGluaXRyZCAvY2FzcGVyL2luaXRyZDsgdGhlbgogICAgICBib290CiAgICBmaQogIGZpCiAgY2xhdWRlX2ZhaWwKfQoKbWVudWVudHJ5ICJFc3NheWVyIENsYXVkZSBPUyAobmUgbW9kaWZpZSByaWVuIHN1ciBsZSBQQykiIHsKICBzZXQgZ2Z4cGF5bG9hZD1rZWVwCiAgc2V0IGNsYXVkZV9hcmdzPSJib290PWNhc3BlciBxdWlldCBzcGxhc2ggLS0tIgogIGNsYXVkZV9ib290Cn0KbWVudWVudHJ5ICJJbnN0YWxsZXIgQ2xhdWRlIE9TIChlZmZhY2UgdG91dCBsZSBkaXNxdWUpIiB7CiAgc2V0IGdmeHBheWxvYWQ9a2VlcAogIHNldCBjbGF1ZGVfYXJncz0iYm9vdD1jYXNwZXIgdG9yYW0gaW50ZWxfaWRsZS5tYXhfY3N0YXRlPTEgcXVpZXQgc3BsYXNoIGNsYXVkZS1pbnN0YWxsIC0tLSIKICBjbGF1ZGVfYm9vdAp9Cm1lbnVlbnRyeSAiSW5zdGFsbGVyIENsYXVkZSBPUyAtIG1vZGUgZMOpdGFpbGzDqSAoYWZmaWNoZSBsZXMgbWVzc2FnZXMpIiB7CiAgc2V0IGdmeHBheWxvYWQ9a2VlcAogIHNldCBjbGF1ZGVfYXJncz0iYm9vdD1jYXNwZXIgdG9yYW0gaW50ZWxfaWRsZS5tYXhfY3N0YXRlPTEgY2xhdWRlLWluc3RhbGwgLS0tIgogIGNsYXVkZV9ib290Cn0KbWVudWVudHJ5ICJFc3NheWVyIENsYXVkZSBPUyAtIG1vZGUgZGUgc2Vjb3VycyAoc2kgbCfDqWNyYW4gcmVzdGUgbm9pcikiIHsKICBzZXQgY2xhdWRlX2FyZ3M9ImJvb3Q9Y2FzcGVyIG5vbW9kZXNldCBpbnRlbF9pZGxlLm1heF9jc3RhdGU9MSAtLS0iCiAgY2xhdWRlX2Jvb3QKfQptZW51ZW50cnkgIkVzc2F5ZXIgQ2xhdWRlIE9TIC0gbW9kZSBkw6l0YWlsbMOpIChhZmZpY2hlIGxlcyBtZXNzYWdlcykiIHsKICBzZXQgY2xhdWRlX2FyZ3M9ImJvb3Q9Y2FzcGVyIG5vbW9kZXNldCBpbnRlbF9pZGxlLm1heF9jc3RhdGU9MSBkZWJ1ZyAtLS0iCiAgY2xhdWRlX2Jvb3QKfQppZiBbICIkZ3J1Yl9wbGF0Zm9ybSIgPSAiZWZpIiBdOyB0aGVuCiAgbWVudWVudHJ5ICJSw6lnbGFnZXMgZHUgUEMgKFVFRkkpIiB7IGZ3c2V0dXAgfQpmaQo='),
  @('.disk\claude-os', 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855', 0, 0, ''),
  @('.disk\base_installable', 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855', 0, 0, '')
)
$SQHASH = 'c2688736937323cdbb5eba858b16c78cbadd5147b95c7f56ef46109824d67739'
$ISOSIZE = 2189191168
$LABEL = 'CLAUDEDATA'
function Say($t, $c = 'White') { Write-Host $t -ForegroundColor $c }
$sha = [System.Security.Cryptography.SHA256]::Create()
function HashOf($b) { ([BitConverter]::ToString($sha.ComputeHash($b)) -replace '-', '').ToLower() }

# 1. la partition CLAUDEDATA et son gros fichier
$dv = Get-Volume | Where-Object { $_.FileSystemLabel -eq $LABEL } | Select-Object -First 1
if (-not $dv -or -not $dv.DriveLetter) { Say "Partition CLAUDEDATA introuvable : lance d'abord copier-sur-pc.bat." Red; exit }
$D = "{0}:" -f $dv.DriveLetter
Say ("Partition Claude OS : {0}" -f $D) Green
$sq = "$D\casper\filesystem.squashfs"
if (-not (Test-Path $sq)) { Say "Le systeme n'est pas sur CLAUDEDATA : lance d'abord copier-sur-pc.bat." Red; exit }
Say "Verification du systeme sur le disque (1 a 2 minutes)..."
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $sq).Hash.ToLower() -ne $SQHASH) { Say "Le systeme sur CLAUDEDATA n'est pas la version 2 ou il est abime : relance copier-sur-pc.bat (avec claude-os-v2.iso dans Telechargements)." Red; exit }
Say "Systeme OK (version 2)." Green

# 2. les fichiers de demarrage, lus dans claude-os-v2.iso
$isos = @()
foreach ($dir in @("$env:USERPROFILE\Downloads", "$env:USERPROFILE\Desktop", "$env:USERPROFILE\Documents", $PSScriptRoot, (Split-Path $PSScriptRoot -Parent))) {
  if (Test-Path $dir) { $isos += @(Get-ChildItem -Path $dir -Filter *.iso -Recurse -Depth 2 -ErrorAction SilentlyContinue | Where-Object { $_.Length -eq $ISOSIZE } | ForEach-Object { $_.FullName }) }
}
$isos = @($isos | Select-Object -Unique | Sort-Object { if ($_ -match 'v2') { 0 } else { 1 } })
function GoodCopy($f) {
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
  return $null
}
$bad = 0
foreach ($f in $files) {
  $p = Join-Path $D $f[0]
  if ((Test-Path $p) -and ((Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash.ToLower() -eq $f[1])) { Say ("OK : {0}" -f $f[0]) Green; continue }
  $buf = GoodCopy $f
  if ($null -eq $buf) { Say ("Je ne trouve pas claude-os-v2.iso (mets-le dans Telechargements) pour {0}" -f $f[0]) Red; $bad++; continue }
  New-Item -ItemType Directory -Force -Path (Split-Path $p -Parent) | Out-Null
  [System.IO.File]::WriteAllBytes($p, $buf)
  if ((Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash.ToLower() -eq $f[1]) { Say ("Copie : {0}" -f $f[0]) Green } else { Say ("ABIME : {0}" -f $f[0]) Red; $bad++ }
}
if ($bad -gt 0) { Say "Il manque des fichiers : envoie une photo de cette fenetre a Claude." Red; exit }

# 3. l'entree "Claude OS" dans le menu de demarrage du PC
Say ""
Say "Ajout de Claude OS au menu de demarrage du PC..." Yellow
$enum = (bcdedit /enum firmware) -join "`n"
foreach ($blk in ($enum -split "`n\s*`n")) {
  if ($blk -match 'Claude OS' -and $blk -match '(\{[0-9a-fA-F-]{36}\})') { bcdedit /delete $Matches[1] | Out-Null }
}
$out = (bcdedit /copy '{bootmgr}' /d 'Claude OS') -join ' '
if ($out -notmatch '(\{[0-9a-fA-F-]{36}\})') { Say ("Erreur bcdedit : {0}" -f $out) Red; Say "Envoie une photo de cette fenetre a Claude." Yellow; exit }
$g = $Matches[1]
$steps = @(
  @('/set', $g, 'device', ("partition={0}" -f $D)),
  @('/set', $g, 'path', '\EFI\boot\bootx64.efi'),
  @('/set', '{fwbootmgr}', 'displayorder', $g, '/addlast'),
  @('/set', '{fwbootmgr}', 'bootsequence', $g)
)
foreach ($a in $steps) {
  $r = (& bcdedit @a) -join ' '
  if ($LASTEXITCODE -ne 0) { Say ("Erreur bcdedit {0} : {1}" -f ($a -join ' '), $r) Red; Say "Envoie une photo de cette fenetre a Claude." Yellow; exit }
}
Say "Entree 'Claude OS' ajoutee au menu de demarrage." Green
Say ""
Say "TERMINE ! Debranche la cle USB, puis redemarre le PC." Green
Say "Au prochain demarrage, le PC ira directement sur le menu Claude OS (une seule fois)." Green
Say "Plus tard, tu le retrouves dans : Utiliser un peripherique -> Claude OS." Green
