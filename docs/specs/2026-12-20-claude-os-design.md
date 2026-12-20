# Claude OS — conception

Date : 20/12/2026

## Pourquoi

Remplacer Windows 10 sur un mini PC peu puissant par un système léger, joli (entre Windows et Mac), écrit en Rust autant que possible. Google Chrome et l'explorateur de fichiers rustyfiles doivent être déjà installés. Le système est livré sur clé USB, avec des captures d'écran pour voir le résultat avant de l'installer.

## La machine visée

- Mini PC, sans écran tactile
- Intel Atom x5-Z8350 (4 cœurs, 1,44 GHz), puce graphique Intel HD (génération « Cherry Trail »)
- 4 Go de DDR3, disque de 64 Go (probablement de la mémoire eMMC)
- Le démarrage peut être en UEFI 32 bits (fréquent sur ces PC) : la clé doit démarrer en UEFI 64 bits, en UEFI 32 bits et en BIOS classique.

## Objectifs

- Au repos, une fois le bureau affiché : **500 Mo de RAM maximum**.
- Un bureau à l'allure soignée : dock en bas, bouton Démarrer, menu avec recherche.
- Chrome et rustyfiles installés et accessibles depuis le dock.
- Tout en français, clavier AZERTY.
- Une clé USB qui permet d'**essayer** le système sans rien toucher, puis de l'**installer**.

## Hors du périmètre (non-objectifs)

- L'IA, les agents et le robot (on les laisse de côté pour l'instant).
- Le tactile.
- Faire tourner des logiciels Windows.

## Ce qui serait un échec, même si ça marche techniquement

- Le système consomme autant que Windows.
- L'installateur efface le disque sans prévenir clairement.
- La clé ne démarre pas sur ce mini PC.
- C'est moche.

## Les approches envisagées

- **A (choisie)** : mon propre bureau en Rust, posé sur une base Linux minimale et sur labwc, un gestionnaire de fenêtres existant et très léger. Original, léger, avec beaucoup de Rust.
- **B** : le bureau LXQt relooké. C'est le plus fiable, mais c'est moins original et presque sans Rust.
- **C** : COSMIC, un bureau entièrement en Rust. Il est trop lourd pour 4 Go et une puce Atom (1,2 à 1,5 Go de RAM au repos).

C'est toi qui as choisi l'approche A.

## Comment c'est fait (mes choix, à corriger si besoin)

**La base du système**
- Ubuntu 24.04 LTS en installation minimale : mises à jour assurées jusqu'en 2029, et pilotes Wi-Fi et son pour Cherry Trail inclus.
- Une partie de la RAM compressée (zram) pour soulager les 4 Go.

**Le démarrage**
- Pas d'écran de connexion : le compte est créé pendant l'installation et s'ouvre tout seul au démarrage.
- Le verrouillage de l'écran se fait depuis le menu Démarrer.

**Le bureau en Rust (« claude-shell »)**, écrit avec GTK4 (sa bibliothèque Rust gtk4-rs) :
- **Le dock**, flottant en bas au centre et semi-transparent comme sur Mac :
  - à gauche, le bouton Démarrer comme sur Windows ;
  - au milieu, les applis épinglées (Chrome, rustyfiles, Terminal) et les fenêtres ouvertes ;
  - à droite, la zone système : Wi-Fi, volume et horloge avec un petit calendrier.
- **Le menu Démarrer** :
  - une barre de recherche ;
  - une grille des applications ;
  - des boutons Verrouiller, Redémarrer et Éteindre.
- **Les panneaux rapides** :
  - Wi-Fi : la liste des réseaux, avec connexion et mot de passe ;
  - Volume : un curseur.
- **Le fond d'écran** : un fond Claude OS par défaut, qu'on change par un clic droit sur le bureau.
- **Les thèmes** : un mode clair et un mode sombre.
- Les notifications sont affichées par mako, un petit programme existant.

**Les applications incluses**
- **rustyfiles**, compilé depuis ton fichier zip. Sa version Linux est encore en cours de développement : s'il ne trouve pas de carte graphique compatible, il bascule sur un affichage logiciel.
- **Google Chrome**, installé automatiquement au premier branchement à internet, avec une fenêtre qui montre l'avancement. Mon environnement de travail ne peut pas le télécharger.
- **Un terminal (foot)**, très léger.

**L'installateur**
- C'est Calamares, en français.
- Il efface **tout le disque** et le dit en rouge, avec une confirmation à taper.

**Les tests**
- Je démarre la clé dans une machine virtuelle et je prends des captures d'écran : bureau, menu, rustyfiles, installateur, mémoire utilisée.
- La machine virtuelle n'a pas ta puce graphique ni ton Wi-Fi : ces deux points ne seront vérifiés que sur ton mini PC.

## Livraison

- **Le fichier `claude-os.iso`** (environ 1,5 Go), à mettre sur une clé USB de 4 Go ou plus avec Rufus.
- **Les captures d'écran.**
- **Un guide en français** : préparer la clé avec Rufus, démarrer dessus (touche F7, F10 ou F12 selon le mini PC), essayer, puis installer.
- **Pour récupérer les fichiers**, deux possibilités au choix :
  - un dépôt GitHub privé, qui est la solution par défaut ;
  - je les dépose directement dans `D:\claude os`, si tu connectes ce dossier depuis l'appli Claude.

## Ce que je règle moi-même pendant le travail

Les couleurs exactes, les icônes, les animations, et le détail du code.
