# Copie le gros fichier de Claude OS sur le disque interne du PC
# Lit le fichier morceau par morceau et verifie chaque morceau (la cle se lit mal)
$HASH = '0599d49595290dfd48f23c5595d7ed5ac7041cc99bfc6f87fab16f16225e7382'
$SIZE = 2049937408
$ISOSIZE = 2189191168
$ISOOFF = 5148672
$CH = 16MB
$LABEL = 'CLAUDEDATA'
$CHUNKS = @(
  '3044d5b3828a7b1b788ab15f3ef2f1e1f837324409e40309bcd1cc852fab3ede',
  '64dd09d8008bf71b45ad8ee978d012d3fc8391851bbcb206b4472e207a205ebe',
  'ab3add2ef8228a44f82c185831523517f9181c20123f33aa7a7e5daba6dc666e',
  'b88dc0e0d62b4ce6fdd4ef569d30688ea275f82bd4ea1ca7d3895b514e78897a',
  '88cecd15ccd5c21a2d5598513a15db2546c89edc39f9e882c5845140dde5a9d6',
  'f8a97dc21e744d3d3734678f9c70a8bece6142e1999bcb65aac09af5536e5295',
  'c5443208f02bb6fa1f2651c4ab46bb80fcef88bde8357c95f793850769ea3c12',
  '603de1bd8f7f31f8c7c36c4bfbca7a08f8aa27b0b5d89dea3e1ba610308fa40e',
  'ad2d12db5b9dd5f5c57e532dd60ec52497e5d2dc37898656ee070119526164fa',
  '66c359377e354d694926fe53e46b499106ce16bcaecc2a80c2be0026dc48f2a5',
  '48f880facb6c163af9e4b5d652ca230b9a46cbdbe4f08dd4efe6d8d52c1763b1',
  '79f268c7fa392fccdb22e22ca6463b090672dbeca2ec1dbb8b1517bb110c091c',
  '6b4df1b463e243d9981233050b9f73b651cef5bc956c7b5e4227a628d3cdb088',
  '6b02b6d51063615e3f39e9d46b1225b4ab6d1e0c6aa2f70c245acaea475196e9',
  'aafc2caf714b03e079a43226598387b4a7045223cffc8653c633d1007c3c3a4a',
  'f8de9292f3c49dbcd38b3b996e4c8f1ab07d98c4f4da4ae5e16436fafb1cbdaa',
  'a1f88269e326a85ada5c91619ea2bcb5b4d693ca5bbdd5bc69889520176b2b93',
  '2807b993eff001d17e21b0240ec367000bc875757c64066b2b7720ac3e81c393',
  '2c2ece7fe34b11fcef2cf0bac7bf79b5d6bc17fc90be5717e0a1d2b51c0fd52f',
  '597056ab9c9e9c2384b0d215325dd0ff8157c5e212a7148d14f57fa3e8f13f32',
  '83f4c8f4e62beb5b7b8bbb9885c910ad32927b411246cfca4a3b39efc6948763',
  '832e6f02c166334263a364c67f11000c34763e5621f36edd559b76746eb2b261',
  'd17f5d97f83885cda958f7bf66212c9cc7c347fee1fe15e8a390a4e1d9506f04',
  'ee927ce04cf33fa1f4f5c3a09b17ef2b22bf889e5562c98e5d758cce79aefe1d',
  'c4d1ec37cfbbaa92587db03d713637ab463b82c0fa095c175819884c92f6f3d3',
  '5b0c1a5888b6644760a4143fe782df41dd16ec143cdb56801823eef85b17e616',
  'df62299ee57b940125858acf48adb3f6856881f93fd587449793ae0523fa34e1',
  '69d22792794f690017f04245e16bfb4aa0413859afc36f5cc2caf2b2de16ba57',
  '5cb147223b08f9838bd663233a35c6eb2f68846ca685886a4f21795b8168fe53',
  'b8a9a749410e80d8f17c4edc9a91f9dc6b2d7294b09c85129cf65e3d03a15e74',
  '059bbefe4ba3464758a12a47300519f77d85e9778ed92243a96ac20dcfeb0f0f',
  'd461acddabc1b3d3236f5ed6297e0672558e697ccce238c251d3dd4a18a3a477',
  '0fd3993f5e149b8066d41d20d684ed7b9442ee927b7ac083909724d34104407c',
  '0c952da01d2b2b5ffe044a8061ed23bc2b789bfd4552e97990f967777ede65c0',
  '46b52dd1a10c6dd4b6d81afa66e94fb4296bee55c11780f77395be186ff2c538',
  'ea9d040e8bb2fb0d259b531320a327979ec4d63d6a44a544d4c2feca45fb1748',
  'fbee72b6fe6e342010d55d8c53f0ddfe6e18680e0cda2c78d1565dffa097aefd',
  'ec8669c1378393828e45d4d8371e84e91e32f55df8c8c85d506fb3ec348384c8',
  'e6936de7814a708b2ec8030b470c55956968c79bf7acf29d9dec3a3ae477740d',
  'b5cbec382c2ce7b7910acc48e2a6335ddf186049c0ce27682d66c0629dc35045',
  '23d0da41b81935f870b8f21be8e546062a8f9cbd3c73756e3a825a021dcb0683',
  '34c5292de48e0b6125ef16a3af35bf89b0ce7dc783de5fccbf70ad9e58ac7dc4',
  'b1d224b05762cb826871f8c3a0a9312f536ba163bf49e5971494a4e886f6fb9f',
  '56f125e3267ae71b956b3e8484ff7732e8a79105309145673573f49c87ebac21',
  '33926361c1c14f4835bff3a610645e7b993dbd5d861fed88b30821e3f05d934a',
  'fa9429be86841393e3b9b46faad27376c3f7a0c927746c41c92de09e59568776',
  '4a6c41b0cd85ef8def431ca6b808007b1014a83872ff63e17d4623c91d44d97a',
  'bb7d74e67da50af3d3c04993f679d9d7be0263934b3a55033c208360fb84a3c5',
  'bf5e195b183f0954694836d3389466177fa4942790d5403e63d5b922c6b0548b',
  'f92b98b91b625a83162a139a8663b74257f89d9325f24403139d6148f7848cab',
  'ea0164aee0ccf0225ac2efeb42cf315810627c1019da7f1402c576106ba5e040',
  'c581088555a2548941f22c018a562571c5418a26f41028a2d537fd20a780d8e8',
  '0fc1f2aee9bd09bf5b864775f15ca9089fcf295126706e1d86ec968431111b33',
  'bd1a32702f64938caf990d90d220d22e0db36c76654d75e03b12eea77d2f07ac',
  '0fecee849005cae8ec06085d7c1a7709e34e6941fbb6a623dbec7f7b0390ff10',
  '7ecde631b64ee952bb2e6cf5c33668d647a4d7d7955b2574b159282dde83dae3',
  '75ab519519d631689ffa439a733a7cb2ffe5ce6d183c791ea4ae893667ec8395',
  '53a6a7d5aa781cc47659e999aad27491c1b230e119d125829abdcb99b3221bd3',
  'c7a4e6ec2d8a367a105f8a3a7f9ac0431ad8baa1328a5740fbf5ab344a36afc1',
  '0007c739a648823334083456e1bc18749f119f0a445b4cc7f41e609adfcff984',
  '4cb30968aaee8e218a3e7642f6922dba1c37d361a10ea2d9c2c6934766213bbf',
  '5b51b9fa1ba8630eb993fd02befee4fc131ea0b11afc0baadc0c890967d344a9',
  '05d146ccc5a699316a92968ab70c5f12399e7a4c0689cc5de83b037c50ea924e',
  '9424d3a44a2e6819d4896260f16eb1ab005c96b3ad93ba8af7d34ec2e9754feb',
  '82be8027da2100aaf7b2804d14cd00f1ee8dd609d22b5ef8277eff633761c9fb',
  'e85ec3a3de5fd7e360b209c432953fd75b52613d4c1e941cc2f6dde635a29221',
  '04535c27eb3357ae5c919b26018613dbd07afd29ff703729c8d8b4488d47c958',
  'a764051ebc2c66133f2fb16826014da728d5a97549f4674d1c6654eacd5f8edf',
  '18f2421caf19253a57efd7658ab8a0add8ead10318bef8422b19a6eedc274f63',
  '80111df9282c875a2d4765e19e601a89e1c696bd21e685e26a91a46a7c453eab',
  '2ed66ea45e8daacb069778dd801c1b31fff9d1edd1fd3710b6a59ba55644cf95',
  '612e8279ea6188beb11eeeaec7e75f97f7f275052f77cd5832476aee97726271',
  '14c9897833ff4f39154adf49e7fd409d2ef6c00a4e96616fac4b3554b8b76585',
  '83aefcadb0a85c371c7365c47cf16d47b999680ffc8e05515ac3ab18488c058c',
  '1f175afdfcf92a3ad181b4906c8a527de8e2af580acacc0baa5958f29b120475',
  '96e44900197a38554ac62366a20777a21a213ce521dceededc81192661a440df',
  '80bd69c0e9865e1d4fd9609cb08218be08350074c2ce72d77e147825670a76ba',
  '3dc093fc2f819d3f7d59cd2b91db30b0ffa26289ed8c14546fed7153a347735a',
  '4fb5724d278c7ff9b689757641f941cbd612c662e1b3cf61fa336d7afe3a4ca1',
  '451d33e7a6848d1851920470f964f57300395b0fc096c37c4bb8714a15690acf',
  'a8c385b77eb6820e1b9ab38ab363fcab551a235188f3c0fc9f082d4a952f9f00',
  '21c1797b8ed9076a7ce40f82052b9b34f917fdfdae1c9971bb4393e49ec68fdc',
  '1f025907a87d112e6bf6da1f339a8c91ffbcad8951a0b5276a24e7c7a69df578',
  '37a0cb44a8d87c97ba3bf6a422f9e00fb636ce05eb6feb88b7d85b63fd734065',
  '2f5715d73103c196ec531c01e643ef34d7e65e2af596cd73a2f8df4ed2f502b6',
  'bc5c0dd6ff7536cf559f74196f3e69c3b3025cd114bacec0b8f6ddede1c91cca',
  '32d74a979f498055a0b1602ad3c658797b967d748706f27a0ab6d38b566eab58',
  '1839bd540f552cb6a60251fb7c61785de580fc65d6f37659e083a4c9781cd899',
  '6b929837de5749aee413e3831068f9ddb931dfdb55b2f08ee532bff975b5ade0',
  'b774a5fa34c57ad5218f29d134a1962ad2e23f6a043326b40eb4abb0c0a66d22',
  '89821b9b27d2b306af91dd529ce08c13659936b153a791f4393970dc6ff9775a',
  '089458a57614c0429e2985ddd25588fd2450ee595753444a6827c49ad8e72e3d',
  '02383d99da8b234a5cc2d0aedd10c5b3b8de593209ee8ff89d5b7ad07b2ada0a',
  '69545fe07752209c21bfbcce1f9a2a26a106c19e6b96180952130ac8bb6fb4fc',
  '9b068e4ad83a7f00fb4f215b5a6f6a6f56d48ff2285c134639b7ddcf20330e41',
  'c748a130a9a158186ee62e20f4845964435c0dc22bd7f762900f4560586620f4',
  'a134950d630e4c60e48bebc848550a8fb8fe0a80347b0d6fcb28ab204bed63f8',
  '7dd15df5b0b317315f7818c961322865a26a63c997f5fb90c0132bdb4b8ee7f8',
  '40a237f4cc86e82113e594061631a71303b5139aa5b37a5fec5bb1225ac22007',
  'f0228745728a2a959efde95e43b66936e8e883920111563452e38771058a17f4',
  '53bec9ee7f5cf6c262f831933b1ba6b9da60e1f4b7d41840219af8f1982d2530',
  '1366e3ed4583eebd35b3453058509627c1b37311565d46a2ab76551c48cb0d51',
  '3525a31af12f7d1403650bd2fb88b925b1313b11f295cb052028866f50bb2d51',
  '7ac2f2c52445d926bfcef28f92754fc55afc58263982091504b9233d198f40d0',
  'e63d528d7398ed85e806d8ee77b435ad1b3128804c3810b3829bdaca7e396908',
  '4760e82eae2cfe65ee59c3cff8da1606cd7b69a06709ce75efd4ffb9fae57c31',
  '0225125390f4ae565976f65acf988bd920ce15e5cf7cdfcd59ecc8bc7b6bd4a4',
  'd488397fcb8df1865cd9b57f18d25c0dec52d538d73efb81bc37a3d1f90acc6f',
  'b300932bf7fb6be8b06aa4d5cff7693ef0e62d410c5672abfc694a7427dba3cf',
  '01658f9eb41dbb8e9edf72cbb6761931063ae45779b26040c1d74b2814a677a7',
  '57262ac663aab2a25541f9938c5247f4a36ee61cf9467550892ffeba027ed6c3',
  'bc2aae9e5df73105cea8da24b3c74427260004416237d6f3b977caeb56d4d66e',
  '695687444259fb77f967addd11f00a96b459bfc51d7e3bfcdf53fc27e56504ed',
  '94139851058df21bdc97bae190bec2be4d7cb279a2b84421e911416c59444dd4',
  '02cc85a4e5b9b97db63194076c4e883697839de99ddf5e27b09b28f212254083',
  '1ec25348800be0ea8e4e2a52f586fed1376162901831a4f7e5d731646aa066ab',
  '8519694ac29000bde353af8194f83c407a6fd4fc58c32c40f4a0a6c53e7b2080',
  'd7747bd90b43b5e59f9301f5d03304b7ba8be6a88b6378981b0fc5f09d8e8efd',
  'bbc255681f2636d99c35b55e7fb382e2ce7f9e264bdfbd90f62ef709bafd7500',
  'f2c862cf987ef4d11dec6db472f62e1951bd85000bc87a4179b8a6cd71014961',
  '0e12d4b104b783105fdbb3457e4a0efca272ecab159a7988ab2c4e8b8381f076',
  '69ccaf739f8ea11d1d882f619c12afca117adca2f5248978411e16fbec5be15d',
  '726994964b03cc2a2cf575c15e040dd49c723d742f7d1542b83b40d9a1843602'
)
function Say($t, $c = 'White') { Write-Host $t -ForegroundColor $c }
$sha = [System.Security.Cryptography.SHA256]::Create()
function HashOf($b, $n) { ([BitConverter]::ToString($sha.ComputeHash($b, 0, $n)) -replace '-', '').ToLower() }

# 1. la cle
$key = $null
foreach ($v in Get-Volume) {
  if ($v.DriveLetter -and $v.DriveType -ne 'CD-ROM' -and $v.FileSystemLabel -ne $LABEL -and (Test-Path ("{0}:\casper\vmlinuz" -f $v.DriveLetter))) { $key = $v; break }
}
if ($key) { $K = "{0}:" -f $key.DriveLetter; Say ("Cle trouvee : {0}" -f $K) } else { $K = $null; Say "Cle non branchee (pas grave pour la copie)." Yellow }

# 2. les sources, de la plus sure a la moins sure
$sources = @()
$seen = @{}
$dirs = @("$env:USERPROFILE\Downloads", "$env:USERPROFILE\Desktop", "$env:USERPROFILE\Documents", $PSScriptRoot, (Split-Path $PSScriptRoot -Parent))
foreach ($d in $dirs) {
  if (-not (Test-Path $d)) { continue }
  foreach ($f in (Get-ChildItem -Path $d -Filter *.iso -Recurse -Depth 2 -ErrorAction SilentlyContinue | Where-Object { $_.Length -eq $ISOSIZE })) {
    if (-not $seen.ContainsKey($f.FullName)) { $seen[$f.FullName] = 1; $sources += ,@($f.FullName, $ISOOFF) }
  }
}
foreach ($v in Get-Volume) {
  if ($v.DriveLetter -and $v.DriveType -eq 'CD-ROM') {
    $p = "{0}:\casper\filesystem.squashfs" -f $v.DriveLetter
    if (Test-Path $p) { $sources += ,@($p, 0) }
  }
}
if ($K) {
  foreach ($n in 'filesystem.squashfs', 'filesystem.squashfs.cle') {
    $p = Join-Path $K "casper\$n"
    if (Test-Path $p) { $sources += ,@($p, 0) }
  }
}
if ($sources.Count -eq 0) { Say "Je ne trouve ni claude-os.iso ni la cle. Mets claude-os.iso dans Telechargements et relance." Red; exit }
foreach ($s in $sources) { Say ("Source possible : {0}" -f $s[0]) }

# 3. la partition CLAUDEDATA (creee si besoin, 3 Go pris sur C:)
$dv = Get-Volume | Where-Object { $_.FileSystemLabel -eq $LABEL } | Select-Object -First 1
if (-not $dv) {
  Say "Je prends 3 Go sur le disque C: pour Claude OS (Windows et tes fichiers restent)..." Yellow
  $c = Get-Partition -DriveLetter C
  $sup = Get-PartitionSupportedSize -DriveLetter C
  $new = $c.Size - 3GB
  if ($new -lt $sup.SizeMin) {
    $need = [math]::Ceiling(($sup.SizeMin - $new) / 1GB)
    Say ("Pas assez de place sur C:. Libere environ {0} Go puis relance." -f $need) Red; exit
  }
  try {
    Resize-Partition -DriveLetter C -Size $new -ErrorAction Stop
    $np = New-Partition -DiskNumber $c.DiskNumber -UseMaximumSize -AssignDriveLetter -ErrorAction Stop
    Start-Sleep 3
    Format-Volume -Partition $np -FileSystem FAT32 -NewFileSystemLabel $LABEL -Confirm:$false -ErrorAction Stop | Out-Null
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

# 4. copie morceau par morceau
New-Item -ItemType Directory -Force -Path "$D\casper", "$D\.disk" | Out-Null
Set-Content -Path "$D\.disk\info" -Value 'Claude OS' -Encoding ASCII
$dst = "$D\casper\filesystem.squashfs"
$out = [System.IO.File]::Open($dst, 'OpenOrCreate', 'ReadWrite', 'None')
$out.SetLength($SIZE)
$ins = @()
foreach ($s in $sources) { try { $ins += ,@([System.IO.File]::Open($s[0], 'Open', 'Read', 'ReadWrite'), $s[1], $s[0]) } catch {} }
$buf = New-Object byte[] $CH
$total = $CHUNKS.Count
$failed = 0
Say ("Copie en {0} morceaux (quelques minutes)..." -f $total) Yellow
for ($i = 0; $i -lt $total; $i++) {
  $pos = [int64]$i * $CH
  $len = [int][math]::Min($CH, $SIZE - $pos)
  Write-Progress -Activity "Copie de Claude OS" -Status ("Morceau {0} / {1}" -f ($i + 1), $total) -PercentComplete (100 * $i / $total)
  # deja bon (programme relance) ?
  $out.Position = $pos
  $n = $out.Read($buf, 0, $len)
  if ($n -eq $len -and (HashOf $buf $len) -eq $CHUNKS[$i]) { continue }
  $ok = $false
  foreach ($in in $ins) {
    for ($try = 0; $try -lt 5 -and -not $ok; $try++) {
      try {
        $in[0].Position = $in[1] + $pos
        $got = 0
        while ($got -lt $len) { $r = $in[0].Read($buf, $got, $len - $got); if ($r -le 0) { break }; $got += $r }
        if ($got -eq $len -and (HashOf $buf $len) -eq $CHUNKS[$i]) { $ok = $true }
      } catch { Start-Sleep -Milliseconds 300 }
    }
    if ($ok) { break }
  }
  if ($ok) { $out.Position = $pos; $out.Write($buf, 0, $len) }
  else { $failed++; Say ("Morceau {0} : impossible a lire correctement" -f ($i + 1)) Red }
}
Write-Progress -Activity "Copie de Claude OS" -Completed
$out.Flush(); $out.Close()
foreach ($in in $ins) { $in[0].Close() }
if ($failed -gt 0) {
  Say ""
  Say ("{0} morceau(x) n'ont pas pu etre lus. Relance le programme (il reprend ou il en est)." -f $failed) Red
  Say "Si ca recommence, il faut re-telecharger claude-os.iso. Envoie une photo a Claude." Yellow
  exit
}
Say "Verification finale du fichier complet..."
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $dst).Hash.ToLower() -ne $HASH) { Say "La copie est abimee. Relance ce programme." Red; exit }
Say "Copie OK !" Green

# 5. sur la cle, on renomme le gros fichier pour que Linux prenne celui du disque interne
if ($K) {
  $kf = Join-Path $K 'casper\filesystem.squashfs'
  if (Test-Path $kf) { Rename-Item -LiteralPath $kf -NewName 'filesystem.squashfs.cle' -Force }
  Say ""
  Say "TERMINE. Redemarre sur la cle comme d'habitude et choisis 'Essayer Claude OS'." Green
  Say "Le systeme sera lu depuis le disque interne du PC." Green
} else {
  Say "Copie terminee, mais la cle n'est pas branchee : branche-la et relance ce programme pour finir." Yellow
}
