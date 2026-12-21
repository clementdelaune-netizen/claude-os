# Copie le gros fichier de Claude OS sur le disque interne du PC
# Lit le fichier morceau par morceau et verifie chaque morceau (la cle se lit mal)
$HASH = 'c2688736937323cdbb5eba858b16c78cbadd5147b95c7f56ef46109824d67739'
$SIZE = 2049937408
$ISOSIZE = 2189191168
$ISOOFF = 5148672
$CH = 16MB
$LABEL = 'CLAUDEDATA'
$CHUNKS = @(
  '87ca0c8ccc0cbca5d9ddb8e204a64707a920c7389c6c4c2c6ebfb69e39e20f39',
  'e0c1b20222e88916e8b21beb8590bb830a506b771b3fff7f81448646f70e3dea',
  'f48f29d40711573a0184b4fef299aa6b45455b4233c1336f7841b102f740d178',
  '0ae0fb68a513593affec04465b9b46b8fb031098c05a718fd6601b22e94a62db',
  '07abd426bf19bbd22c1335968c89e18c0afed7cd9131a4596d05c64da6581278',
  'e777a2dca97420c3f799b33a685af3fec28a2e066872d407eb3e7cde96bcdbee',
  '3fde05a2461a1b01e60a24ca9aacce4dfd04f0182c1643ed66d5e36342084408',
  '5f2622312db3b2cdb98f884faab5e01526d4b16f22d21a2e895e09320bdf7e77',
  '641fb9e424b9543f63204b9acbdf5e0478ce0ff195055bfd4c077bf497ca41ad',
  '8c74a3b798112d8b9c619220f1b5fbf18203b93157352687048bf8f89620b21a',
  'd7d354353eae2bfcde07467924446576838fced3f9b68b36ea3f2dc1040c54af',
  '837356369b32eeff9242528dc7af5b15a996a2f458752e7aa4fcddb74a90503c',
  '4aec8c976086a62407a5ecc176e11746792a981e02cd6691f634d6279b50cefc',
  '9b23df4713db4d88149d5bcb6297dec4463a15765adb578fe0ee7d89821d251b',
  'db888164c799c7b19e21c020057be80a508f23f74d991d86df887b7c4a78cfce',
  '3cffdb7571a2c8d48f5275afa0f3a30e6e47621276f0af2c3add703f93be0129',
  'dc1ec680c73606d3cff5a355c70858ea6eb6546bb2a3d4950aee14f307e5b188',
  'ba9f2161b771ed10b093038d81e5a423bbdba52ad1eb37c9b09a47f02d2f2982',
  '8fe87338f3d10f2f8813e4c153f52b59821cd1f7a1f824f6283dfdce920075aa',
  '31354e31ac0cdd563e12084261d36f54975c5025075b30b0d5cb04546ec5bf94',
  '455d64d74cf1a16b2721f893d5bb6ed16955295df45e8d545502d88216e4d3be',
  'ae0e310f2df22cbc5dace5d8ad02a8afb019b6d17305fc24277927c9d79c231d',
  '11692c575e3f000be375ba719748b4026949cbd219f206dcf69f0d6cab3dd30c',
  'e8f03c723e70d2b873bfd91096a0b21c6a9a04a5c34cbab1e8b3a180eb56b42c',
  '8b1c4411d2a563748c48e69ab2291c0f82e24237d738a8bc43879b940cf5099d',
  'cac7989534a6df75daaea3739f557316f825acea6b6f01ffb379219bedd892b3',
  '09a30af383c528c4213ed2bfacf9ff3745093f88e96e68c8a1b5be8de74b03e1',
  'e41b6a08fd80d6a7a1801165d2afd6a00d4f84f8af203796a4825321c3157929',
  'be8ca9367f7fe86525d3174b0a125aa4f5e8cdf6523ab57943524bd6b47d21a5',
  '2b5c6fe4aeed56e2c8265bea8ff37e761b356277094b81d7174e0765ba8a5097',
  'eaaa39f8322c14edc4b2b6dc78f703e8f07ede606f5fade3f74e220828b1c990',
  'd8796c350341d4ee7219b8f10d37d81edc1b01d390f0430c927390d538ea20a9',
  '7c6a14144993fe53bd01179bc3aafdd70ced6c44e7c4ae99b6564ad42923ac0e',
  '3b61abf0ac098cc1fa9120bdb472eb2f64983c1a62443cd4462c87c8cbac056e',
  '8b89a10b376c0daac6f46362d906ca5fc0c9986a0f5559d7dd866ddc64af972d',
  '0532d9094b69c17a1c5fda1eababa1ca6895cb327eda0cc00eeb5e24da6da4b3',
  '03441504ace5338c68ec76719828f8ac01e47a84d40bcffbad5eee180355a0d9',
  '6a777eba656604ac85d7e998fecfef1b2981c65270cc43cc6a67711749ba3ad8',
  '096a6b806b838b20e5e8744970889c0f40cd5ee9904abf39e2133ceecb366107',
  '4e30796483d723093c43e7c0e5f4afbef25c638cbe9caf7072155381a4c09c8d',
  '2f905177ccd0f3fee2a862423aac2415fd5c2162175ba0c12ab211237067a3ab',
  '53610304c1f34a2b10793a0aad7e12ebad348bb5790e72393a82f27e62eb4a09',
  '3b747d458cbb24ebbd47ee3f8773c6ee226dc76e9af8f0665aa3466243e37927',
  '7b85d8ea8d665e78b90b95b8319ab2045283aceda26b4e90b412067a5e33725d',
  '6f642ff8b3225e52357306eb313d2c1c212da9c2c3fe789f56bf4997d6a46d64',
  '5f1214654d1e1b28fcfdc83a369fc0f05d5b9cc7625166e1d16293ac84b52700',
  'e2ec9149998b1c4448de41513259aeecea8c6a7498eca46650045cae5829bd5e',
  '6762d9c8c43052faa6f9a1d6893ee6cee68aff0db062401e5fa484e4ca15c5df',
  'fc380ecbd14f123232987c140dc64073d48b640077907fbdbbd21e5011e06f98',
  '2c6c0ac6f76ff0cf78b53c6c03da95c33b098af1bbb94bc59cd0751b5842ab8d',
  '7d4c2767a3ea584b53eab071242226a3cc5b9b60460eed4f2fbed73ab4619eeb',
  'b15a15c47bf9da029ce8fa24490cdca97e80ed11e40ddcf8cbb6425d09b5be50',
  '4832e487cbd2678f3a6954ff156bdb307196cd448152a2bd8f38d3b95d394587',
  '3e49bffe220eb088906364add7827ff0d1121f19a43ef869b5eab1732223fbf2',
  'd5d634b9c44d4c017eb49010b79da482def07ea9ecfd5f0db5762cc6c266e54c',
  'f8b6acf513f09b71696ab7cd712fc426d9a7773757562151a996eec385c336a1',
  '5e080463e95ceb6e26e3ddf51d4fa5e619dfbffd7792257ec0077817f8ebeca7',
  '8804ffd78c0ed9fd1caa4f2c5f7ea44f4816ecebdfd10e18fcc1b1915333ec9b',
  'b08806ddd06122ce970ccf1298080e55d89b0dd67da46c4147ccc6227fdcc8d1',
  'c78dde5c025da78cf04a7790d864fb9e4717a8473394c702539885b932470bd5',
  '8398bd792f7321824e7b31da58ecf898e5528648190c12fc41c3873ebb4bf0dd',
  '74c62f7d837c4c2379d11e67aad8fe0c4936baadace171ea06a7549b3332c8dd',
  'c6c9db0a10a0ab7e16427dab1863e84975c7336a7827f1d6fa7d90459a3eef23',
  '14aa9dc02ffa7a15a1ad54eed2ac87a7bcfafb2260121388c2cbad74bc12f97e',
  'c4a68fd71d71412311b0b546ad25c0b90c1823d993f569629107c82bc4f42b33',
  'f7b6fdccaef65ccc8d5fb1a16551c9b9311eca53e4450fdaafc7520958a9e88b',
  '7bf421c6c2f27911a51b066a7e2d23a4821fda3857c3346b58702ce3f7cbb8bd',
  'f898a932d17edc9166410da0a8f0f90584afce9aa9ca5fce9de2eb1d47f3a1e4',
  '3f8e54a4600cfb9bc4d38d545a303ef9269b7d88fb6cb00368e47c4d16e865d4',
  '8e649c8cac9b44e9aa699cf1a4fa1e93f999013cf75913ee8ab23c9110ae3e8d',
  'f0d7164ba1a661f17227670f380334a3a4b262d95200ea49ffaf9d5333ed6ee0',
  '988e04bf61b9696a2eda8d7a76cb568e091dcf79474356f40aadeb9535d791cf',
  'acbb464dc03b6f75381ef76c3b95236325f4512dd7e0dfbe4c5013473c8447ec',
  '1c8d4fb10b402f19178af872c6f072d2d8408d5a3cb55a9e07a9b6e04ebe17a7',
  'f7b1d0c335800c35a2269eda4578e5f9ef36eaa61bef959452afb608f07b067a',
  '27761b0e5c657b5945c0b7ebde16f648069817784a9f0ca558fb7382b85222e1',
  '9f86039e8ed4908ec8ee0d30594971d9650c88bac5b09b75378ca13b3dc00576',
  '852d63e3f4818edc93a5a9df9d290959b7d10d7c3bcfbb373b35147f99751fa5',
  '0da9c80c8a3f1dc11498201011990e1569dca54f0dd90fc322d020be85349fca',
  '7cb40edc6d95846785970b84db9290baa1df90fa4f69614d1cb0474e490fc71c',
  '2d1fad2eb2f5d8c6599a8d50b2a2c254df1848536ce28eae864d02b0fd65bbd1',
  '35150386da91db17c0a5e5898fa52ca97e1d78c17338e673ac68747b294f867a',
  '6ccf4dda05017e3c653f9e612121bdbcf04aa2cae6bcca63b1cad8b5544aef56',
  '39e1ac4c2f87618d92c5e3f1ec116a64d41815038b6ed293b4922616afee0693',
  '9ca420ce3356b4174bb82ee75652e8c815d4e4c956822cbff4bebe9b62806a27',
  '1800c899a350254ed9db9b4589eee188e469316b460a0b558fd2cda54ee2ed50',
  '583e8cfbae8cfad6e65560a346eeea2101099e54b17330ecf6f5b32cfde14c18',
  'b0929f27a339521c0aa11bd62fa6fce16d735f49cc51975b54b083c52404ea5e',
  'b1a1519af3b61abcbac1b39168405aa861ada8476164f862bc32d7ffbbcd6aaf',
  'da80ada53b285bf780d9b754432f002b566f839de118cd2678667d2cc06e962c',
  '2667a6865b42912571081d004f9c997980d2546746846581f5741ef99abb16c2',
  '4d7106b3b3c93909424414743992af721a320f5b07b26747c31ecd9577fd5489',
  'e52ca83ba85866c550679cb63df6413814b66b11e2934958c6ef718a6cfa54c0',
  '20b678fffa4dc86f2779500c2963b3b16c5bc5be692bb5779eb66c583f0fbd98',
  '12c9f09e37bdce17cec98a9cf454a6b7a92b8a9f6d205292d09fffd5dfe53a18',
  '9e32920364f24bdc7134655922841fe3d1ecb21ea269cb3e6a770586b4859d4b',
  '3a9d8d2333038f1723eb7b7a8a92f22a25e35e410423f9bc0a501cb995fdd3ad',
  'da439a352ad2efaac4e1080bc26db83c342f65c223eb5617d66bcf7c80a12087',
  '042c94858cbe100759a6165c22fbf2ed1e38800720ebdf659ed1140cecc126d3',
  'faba5d5c088884e11ad5ed97ed78cf28126ba897a35399d0f54d89ac22d68bea',
  'b2274727ef2d8acf56cc31b121a19e55dfc57b95d7ab35d1b77c3a7ca2addd83',
  '9dd16cb48199754d3ca5d4cf2b08d3c4edbb8bcd10677fc5be3ade927d73ed61',
  '3ef7e833d20c48327014ae887e046619e7b08ace40ef0eb533428c9b55011fab',
  '0878da626fb0021eb4b38816ff7cd1c325e43f2a37e51922f29e60cb912b776d',
  'd00c27da68d8faaee6a43775bcf5f7119a6a77da5fdf23afdc207da37a6e60b9',
  'd50317571e3fd41bc56e02f13cd9411d0581b7965346bb8014b4335fa4c5d235',
  '3017af8da18b78143835a9f8d4ad137870841d36842448d7d34419ac2a23364c',
  'c44e819085e51bb5b1d7c8217884917b27ebcdf05e8ce38965c15959a26b273e',
  'e977b69395363dd236b559e8a448d83395ac46c8834b2e4a91858ff1c6e47b24',
  'e378c12fec8ae24a46d3ecefd5948d818f258ab16ec24ad8eb539244c817ee22',
  '8d96844405a1b725c7d75e92261abfc3fd793097ae14f37d2091042b5c7c740e',
  'c793813458e8af93ec89c4586c9396e1d5e5dc246a9913a3d0ab8fe03579df7f',
  '75bfd72681ec12210b02643f68b63200d22a1410bc8403e181ef992c19b0c234',
  'a193245bc400be96a13d849b215eac0b94c582981299c9b1476dfbe8cc617ba3',
  '1180bcd3ed5d746e0fe5c1294815ed036b92e857fe88cd2bb4ad260a23aff495',
  'b1595a6a4810802513995129121152de2cf16e7fce972b98369fa60d3bd57811',
  '0bcf726dbd65e2e4b04811f56ee58906741a4769eaf49310a0cda925ac5ce87e',
  'da237216af72a1be4737c1fc7e9184d236bb4773611252339a06dfd55199624b',
  '490405ef0dfdccf0f8ddb0f14095a7083215e5a5124cdef3739b862d85c8eed2',
  '959aedd978992773f978e567920fb179b54586b32a0d65ff5a488b088fb4c053',
  'ffd5818082c08205b6803cc2be5a8558788f1609b9ea62cd2aa9ce79f5d67c5a',
  '4096f56d19fad0d5e3c50e8ba72e456626161dc687da94d7430d24887942a556',
  '250c50b1d7ea7afa9fb995e26415d379a5c21ba706c700888753a9f6bb2772d1'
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
$isos = @()
$seen = @{}
$dirs = @("$env:USERPROFILE\Downloads", "$env:USERPROFILE\Desktop", "$env:USERPROFILE\Documents", $PSScriptRoot, (Split-Path $PSScriptRoot -Parent))
foreach ($d in $dirs) {
  if (-not (Test-Path $d)) { continue }
  foreach ($f in (Get-ChildItem -Path $d -Filter *.iso -Recurse -Depth 2 -ErrorAction SilentlyContinue | Where-Object { $_.Length -eq $ISOSIZE })) {
    if (-not $seen.ContainsKey($f.FullName)) { $seen[$f.FullName] = 1; $isos += ,@($f.FullName, $ISOOFF, 1) }
  }
}
# la version 2 d'abord
$sources += @($isos | Sort-Object { if ($_[0] -match 'v2') { 0 } else { 1 } })
foreach ($v in Get-Volume) {
  if ($v.DriveLetter -and $v.DriveType -eq 'CD-ROM') {
    $p = "{0}:\casper\filesystem.squashfs" -f $v.DriveLetter
    if (Test-Path $p) { $sources += ,@($p, 0, 2) }
  }
}
if ($K) {
  foreach ($n in 'filesystem.squashfs', 'filesystem.squashfs.cle') {
    $p = Join-Path $K "casper\$n"
    if (Test-Path $p) { $sources += ,@($p, 0, 5) }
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
foreach ($s in $sources) { try { $ins += ,@([System.IO.File]::Open($s[0], 'Open', 'Read', 'ReadWrite'), $s[1], $s[2]) } catch {} }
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
    for ($try = 0; $try -lt $in[2] -and -not $ok; $try++) {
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
