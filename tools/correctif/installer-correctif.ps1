# Pose le correctif de Claude OS sur la partition CLAUDEDATA (installateur qui ne s'ouvrait pas,
# fenetre EFFACER sans clavier, blocage des processeurs Atom), puis redemarre une fois sur Claude OS.
$FIXHASH = '94ecfae82d4f0916115106bed4150305c9e93caf5be8369413270c776bb05f5f'
$GRUBHASH = '1f9b8c55913219aa6c71ee14516ab7de70d35c984fe16e86a5e7d13fe7b772c7'
$GRUB = 'c2V0IGRlZmF1bHQ9MgpzZXQgdGltZW91dD04CnNldCB0aW1lb3V0X3N0eWxlPW1lbnUKc2V0IGZvbnRvaz0iIgppZiBsb2FkZm9udCB1bmljb2RlIDsgdGhlbiBzZXQgZm9udG9rPTEgOyBmaQppZiBbIC16ICIkZm9udG9rIiBdIDsgdGhlbgogIGlmIGxvYWRmb250IC9ib290L2dydWIvZm9udHMvdW5pY29kZS5wZjIgOyB0aGVuIHNldCBmb250b2s9MSA7IGZpCmZpCmlmIFsgLW4gIiRmb250b2siIF0gOyB0aGVuCiAgaWYgWyAiJGdydWJfcGxhdGZvcm0iID0gInBjIiBdOyB0aGVuIGluc21vZCBhbGxfdmlkZW87IGVsc2UgaW5zbW9kIGVmaV9nb3A7IGZpCiAgaW5zbW9kIGdmeHRlcm0KICBzZXQgZ2Z4bW9kZT1hdXRvCiAgdGVybWluYWxfb3V0cHV0IGdmeHRlcm0KZmkKc2V0IG1lbnVfY29sb3Jfbm9ybWFsPWxpZ2h0LWdyYXkvYmxhY2sKc2V0IG1lbnVfY29sb3JfaGlnaGxpZ2h0PWJsYWNrL2xpZ2h0LXJlZApzZXQgY29sb3Jfbm9ybWFsPWxpZ2h0LWdyYXkvYmxhY2sKCiMgRMOpbWFycmUgbGUgc3lzdMOobWUgOyBlbiBjYXMgZCdlcnJldXIsIGxlIG1lc3NhZ2UgcmVzdGUgw6AgbCfDqWNyYW4gKHBvdXIgcG91dm9pciBsZSBwaG90b2dyYXBoaWVyKS4KZnVuY3Rpb24gY2xhdWRlX2ZhaWwgewogIGVjaG8gIiIKICBlY2hvICIgIEVSUkVVUiA6IENsYXVkZSBPUyBuJ2EgcGFzIHB1IHNlIGNoYXJnZXIuIgogIGVjaG8gIiAgUHJlbmRzIHVuZSBwaG90byBkZSBjZXQgw6ljcmFuIGV0IGVudm9pZS1sYSDDoCBDbGF1ZGUuIgogIGVjaG8gIiAgKFVuZSB0b3VjaGUgcG91ciByZXZlbmlyIGF1IG1lbnUuKSIKICBzbGVlcCAtLWludGVycnVwdGlibGUgNjAwCn0KZnVuY3Rpb24gY2xhdWRlX2Jvb3QgewogIGVjaG8gIkNoYXJnZW1lbnQgZGUgQ2xhdWRlIE9TLi4uIgogIGlmIGxpbnV4IC9jYXNwZXIvdm1saW51eiAkY2xhdWRlX2FyZ3M7IHRoZW4KICAgIGlmIGluaXRyZCAvY2FzcGVyL2luaXRyZDsgdGhlbgogICAgICBib290CiAgICBmaQogIGZpCiAgY2xhdWRlX2ZhaWwKfQoKbWVudWVudHJ5ICJFc3NheWVyIENsYXVkZSBPUyAobmUgbW9kaWZpZSByaWVuIHN1ciBsZSBQQykiIHsKICBzZXQgZ2Z4cGF5bG9hZD1rZWVwCiAgc2V0IGNsYXVkZV9hcmdzPSJib290PWNhc3BlciBpbnRlbF9pZGxlLm1heF9jc3RhdGU9MSBxdWlldCBzcGxhc2ggLS0tIgogIGNsYXVkZV9ib290Cn0KbWVudWVudHJ5ICJJbnN0YWxsZXIgQ2xhdWRlIE9TIChlZmZhY2UgdG91dCBsZSBkaXNxdWUpIiB7CiAgc2V0IGdmeHBheWxvYWQ9a2VlcAogIHNldCBjbGF1ZGVfYXJncz0iYm9vdD1jYXNwZXIgdG9yYW0gaW50ZWxfaWRsZS5tYXhfY3N0YXRlPTEgcXVpZXQgc3BsYXNoIGNsYXVkZS1pbnN0YWxsIC0tLSIKICBjbGF1ZGVfYm9vdAp9Cm1lbnVlbnRyeSAiSW5zdGFsbGVyIENsYXVkZSBPUyAtIG1vZGUgZMOpdGFpbGzDqSAoYWZmaWNoZSBsZXMgbWVzc2FnZXMpIiB7CiAgc2V0IGdmeHBheWxvYWQ9a2VlcAogIHNldCBjbGF1ZGVfYXJncz0iYm9vdD1jYXNwZXIgdG9yYW0gaW50ZWxfaWRsZS5tYXhfY3N0YXRlPTEgY2xhdWRlLWluc3RhbGwgLS0tIgogIGNsYXVkZV9ib290Cn0KbWVudWVudHJ5ICJFc3NheWVyIENsYXVkZSBPUyAtIG1vZGUgZGUgc2Vjb3VycyAoc2kgbCfDqWNyYW4gcmVzdGUgbm9pcikiIHsKICBzZXQgY2xhdWRlX2FyZ3M9ImJvb3Q9Y2FzcGVyIG5vbW9kZXNldCBpbnRlbF9pZGxlLm1heF9jc3RhdGU9MSAtLS0iCiAgY2xhdWRlX2Jvb3QKfQptZW51ZW50cnkgIkVzc2F5ZXIgQ2xhdWRlIE9TIC0gbW9kZSBkw6l0YWlsbMOpIChhZmZpY2hlIGxlcyBtZXNzYWdlcykiIHsKICBzZXQgY2xhdWRlX2FyZ3M9ImJvb3Q9Y2FzcGVyIG5vbW9kZXNldCBpbnRlbF9pZGxlLm1heF9jc3RhdGU9MSBkZWJ1ZyAtLS0iCiAgY2xhdWRlX2Jvb3QKfQppZiBbICIkZ3J1Yl9wbGF0Zm9ybSIgPSAiZWZpIiBdOyB0aGVuCiAgbWVudWVudHJ5ICJSw6lnbGFnZXMgZHUgUEMgKFVFRkkpIiB7IGZ3c2V0dXAgfQpmaQo='
$LABEL = 'CLAUDEDATA'
function Say($t, $c = 'White') { Write-Host $t -ForegroundColor $c }
function HashOf($p) { (Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash.ToLower() }

$dv = Get-Volume | Where-Object { $_.FileSystemLabel -eq $LABEL } | Select-Object -First 1
if (-not $dv -or -not $dv.DriveLetter) { Say "Partition CLAUDEDATA introuvable : lance d'abord copier-sur-pc.bat puis demarrer-sans-cle.bat." Red; exit }
$D = "{0}:" -f $dv.DriveLetter
Say ("Partition Claude OS : {0}" -f $D) Green

# 1. le correctif (un petit fichier que Claude OS charge par-dessus le systeme)
$src = Join-Path $PSScriptRoot 'zz-correctif.squashfs'
if (-not (Test-Path $src)) { Say "zz-correctif.squashfs manque : decompresse tout le zip dans le meme dossier." Red; exit }
if ((HashOf $src) -ne $FIXHASH) { Say "Le fichier zz-correctif.squashfs telecharge est abime : retelecharge le zip." Red; exit }
New-Item -ItemType Directory -Force -Path "$D\casper" | Out-Null
Copy-Item -LiteralPath $src -Destination "$D\casper\zz-correctif.squashfs" -Force
if ((HashOf "$D\casper\zz-correctif.squashfs") -ne $FIXHASH) { Say "La copie du correctif est abimee : relance cet outil." Red; exit }
Say "Correctif pose." Green

# 2. le menu de demarrage : l'installation (mode detaille) est choisie toute seule
$g = [Convert]::FromBase64String($GRUB)
[System.IO.File]::WriteAllBytes("$D\boot\grub\grub.cfg", $g)
if ((HashOf "$D\boot\grub\grub.cfg") -ne $GRUBHASH) { Say "Le menu de demarrage est abime : relance cet outil." Red; exit }
Say "Menu de demarrage mis a jour." Green

# 3. redemarrer une fois sur Claude OS
$enum = (bcdedit /enum firmware) -join "`n"
$id = $null
foreach ($blk in ($enum -split "`n\s*`n")) {
  if ($blk -match 'Claude OS' -and $blk -match '(\{[0-9a-fA-F-]{36}\})') { $id = $Matches[1] }
}
if (-not $id) { Say "Claude OS n'est pas dans le menu du PC : lance demarrer-sans-cle.bat, puis redemarre." Yellow; exit }
$r = (bcdedit /set '{fwbootmgr}' bootsequence $id) -join ' '
if ($LASTEXITCODE -ne 0) { Say ("Erreur bcdedit : {0}" -f $r) Red; Say "Envoie une photo de cette fenetre a Claude." Yellow; exit }
Say ""
Say "TERMINE ! Redemarre le PC : il ira sur Claude OS et lancera l'installation." Green
Say "Quand la fenetre rouge apparait, tape EFFACER puis clique sur le bouton rouge." Green
