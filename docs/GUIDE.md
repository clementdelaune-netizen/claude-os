# Guide de Claude OS

Ce guide t'explique, étape par étape, comment mettre Claude OS sur ton mini PC.
Prends ton temps. Lis chaque partie avant de commencer.

> **Important :** installer Claude OS **efface Windows et tous tes fichiers** du mini PC.
> Copie avant tes photos et documents sur une autre clé ou un disque dur.

---

## 1. Ce qu'il te faut

- **Une clé USB d'au moins 4 Go** (ta clé **D:**).
  Attention : tout ce qu'il y a dessus sera **effacé**.
- **Le fichier `claude-os.iso`**.
  C'est « l'image » de Claude OS : un seul gros fichier qui contient tout le système.
- **Rufus**, un petit logiciel gratuit pour Windows.
  Télécharge-le sur **https://rufus.ie** (prends la version « Portable », pas besoin de l'installer).

---

## 2. Mettre Claude OS sur la clé avec Rufus

Fais ça sur un PC Windows (le mini PC lui-même, tant que Windows est encore là, ça marche).

1. Branche ta clé USB.
2. Ouvre **Rufus**. Si Windows demande l'autorisation, clique sur **Oui**.
3. Dans **Périphérique**, choisis ta clé **D:**.
   Vérifie bien la lettre : Rufus va effacer ce lecteur.
4. Clique sur **SÉLECTION** et choisis le fichier `claude-os.iso`.
5. Dans **Schéma de partition**, choisis **GPT**.
6. Dans **Système de destination**, choisis **UEFI (non CSM)**.
   (L'UEFI, c'est le petit programme qui démarre le PC avant Windows.)
7. Ne touche pas au reste. Clique sur **DÉMARRER**.
8. Si Rufus demande « mode Image ISO ou mode DD » :
   choisis **Écrire en mode Image ISO (Recommandé)**.
9. Rufus prévient que la clé va être effacée : clique sur **OK**.
10. Attends que la barre verte affiche **PRÊT**. Ferme Rufus.

**Si plus tard le mini PC ne démarre pas sur la clé :** refais ces étapes,
mais à l'étape 8 choisis **Écrire en mode Image DD**.

---

## 3. Démarrer le mini PC sur la clé

Le but : dire au mini PC de démarrer sur la clé au lieu de Windows.

### Méthode 1 : la touche du menu de démarrage

1. Éteins complètement le mini PC.
2. Branche la clé USB.
3. Allume le mini PC et **tape plusieurs fois** sur la touche du menu de démarrage, tout de suite.
   Sur ces mini PC, c'est souvent **F7**, **F10**, **F11**, **F12** ou **Échap**.
   Essaie-les une par une (une touche par démarrage).
4. Une liste apparaît. Choisis la ligne avec le nom de ta clé (souvent « UEFI: … USB … »)
   avec les flèches du clavier, puis **Entrée**.

### Méthode 2 : depuis Windows

1. Branche la clé USB.
2. Ouvre **Paramètres** > **Mise à jour et sécurité** > **Récupération**.
3. Sous **Démarrage avancé**, clique sur **Redémarrer maintenant**.
4. Choisis **Utiliser un périphérique**, puis ta clé USB.

### Et le « Secure Boot » ?

Le Secure Boot est une sécurité qui bloque les systèmes inconnus au démarrage.
La clé Claude OS est compatible, donc normalement tout va bien.
Si le PC refuse quand même de démarrer sur la clé :

1. Va dans les réglages UEFI du PC (dans le menu de Claude OS : **Réglages du PC (UEFI)**,
   ou avec la touche du PC au démarrage, souvent **Suppr** ou **F2**).
2. Cherche **Secure Boot** (souvent dans l'onglet « Security » ou « Boot »).
3. Mets-le sur **Disabled** (désactivé).
4. Enregistre et quitte (souvent **F10**, puis **Yes**).

---

## 4. Le menu de démarrage

Quand le PC démarre sur la clé, tu vois un menu avec 4 choix.
Tu bouges avec les flèches et tu valides avec **Entrée**.
Sans rien toucher, le premier choix démarre tout seul après 8 secondes.

| Choix | Ce que ça fait |
|---|---|
| **Essayer Claude OS (ne modifie rien sur le PC)** | Lance Claude OS depuis la clé. Windows reste intact. |
| **Installer Claude OS (efface tout le disque)** | Lance l'installation. Windows et tes fichiers seront supprimés. |
| **Essayer Claude OS - mode de secours (si l'écran reste noir)** | Comme « Essayer », mais avec un affichage plus simple, pour les écrans qui restent noirs. |
| **Réglages du PC (UEFI)** | Ouvre les réglages internes du PC (par exemple pour le Secure Boot). |

**Conseil :** commence par **Essayer**. Rien n'est modifié sur le PC.
Tu vois si tout marche (écran, son, Wi‑Fi) avant de décider d'installer.

---

## 5. Essayer Claude OS

Après quelques secondes, le bureau apparaît. Tu vois :

- **En bas**, une barre (le « dock ») avec tes applis.
- **À gauche** du dock, le bouton **Démarrer** : il ouvre le menu de toutes les applis.
- Une **barre de recherche** pour trouver une appli en tapant son nom.
- **À droite**, le **Wi‑Fi**, le **son** et l'**horloge**.

### Raccourcis clavier

| Touches | Ce que ça fait |
|---|---|
| **Touche Windows** | Ouvre ou ferme le menu Démarrer |
| **Windows + E** | Ouvre les fichiers |
| **Windows + Entrée** | Ouvre le Terminal |
| **Windows + L** | Verrouille l'écran |
| **Impr écran** | Fait une capture d'écran, rangée dans le dossier **Images** |
| **Alt + F4** | Ferme la fenêtre |
| **Windows + flèche haut / bas** | Agrandit / réduit la fenêtre |
| **Windows + flèche gauche / droite** | Colle la fenêtre sur la moitié gauche / droite de l'écran |

**À savoir :** Google Chrome **n'est pas disponible en mode Essayer**.
Il s'installe tout seul **après l'installation**, à la première connexion à internet.

Ce que tu fais en mode Essayer n'est pas gardé : tout disparaît quand tu éteins.

---

## 6. Installer Claude OS

> **Dernier rappel :** l'installation **efface Windows et tous les fichiers** du mini PC.
> Il n'y a pas de retour en arrière.

1. Pour lancer l'installation, deux façons :
   - dans le menu de la clé, choisis **Installer Claude OS (efface tout le disque)** ;
   - ou, si tu es en mode Essayer : **menu Démarrer** > **Installer Claude OS**.
2. Une fenêtre rouge d'avertissement s'ouvre.
   Pour continuer, tape le mot **EFFACER** dans la case, puis clique sur
   **Effacer le disque et installer**.
3. L'installateur te pose quelques questions :
   1. **Langue** : Français.
   2. **Fuseau horaire** : clique sur ta ville sur la carte (par exemple Paris).
      C'est ce qui règle la bonne heure.
   3. **Clavier** : Français (AZERTY).
   4. **Disque** : le disque du mini PC sera entièrement effacé. Confirme.
   5. **Ton nom et un mot de passe** : choisis un mot de passe dont tu te souviens.
      Il te sera demandé pour ouvrir ta session.
4. Clique sur **Installer**. Ça prend environ **10 à 20 minutes**. Ne débranche rien.
5. À la fin, clique sur **Redémarrer**.
   **Retire la clé USB** quand l'écran devient noir ou quand on te le demande.

---

## 7. Après l'installation

### Se connecter au Wi‑Fi

1. Clique sur l'icône **Wi‑Fi** en bas à droite.
2. Choisis ton réseau (ta box).
3. Tape le mot de passe du Wi‑Fi (souvent écrit sous la box).

### Google Chrome s'installe tout seul

Dès que tu es connecté à internet, Chrome s'installe tout seul.
Des petites notifications en haut te montrent où il en est (téléchargement, installation).
Quand c'est fini, Chrome est dans le dock et dans le menu Démarrer.

Si ça rate, ça réessaie tout seul un peu plus tard.
Tu peux aussi **cliquer sur l'icône Chrome du dock** pour réessayer tout de suite.

### L'appli Paramètres

Ouvre **Paramètres** depuis le menu Démarrer. Tu y trouves :

- **Apparence** : le thème (clair ou sombre), le fond d'écran,
  et le **mode nuit** (écran plus chaud le soir, pour moins fatiguer les yeux).
  Le mode nuit est **désactivé** au départ. Tu peux l'activer
  et choisir à quelle heure il s'allume et à quelle heure il s'éteint.
- **Wi‑Fi** : tes réseaux.
- **Son** : le volume.
- **Barre des tâches** : choisir les applis épinglées dans le dock (en ajouter ou en retirer).
- **À propos** : les infos sur ton PC et Claude OS.

### Épingler une appli dans le dock

« Épingler », c'est garder une appli dans le dock pour l'ouvrir en un clic.

- Fais un **clic droit** sur une appli dans le **menu Démarrer** > **Épingler à la barre**.
- Pour l'enlever : **clic droit** sur l'appli dans le **dock** > **Retirer de la barre**.

### Les applis incluses

| Appli | À quoi elle sert |
|---|---|
| **Fichiers** (rustyfiles) | Voir et ranger tes fichiers et dossiers |
| **Terminal** | Taper des commandes |
| **Mousepad** | Éditeur de texte (écrire des notes, des fichiers texte) |
| **Loupe** | Voir tes images et photos |
| **Zathura** | Lire des fichiers PDF |
| **Galculator** | Calculatrice |
| **Celluloid** | Lire ta musique et tes vidéos |
| **Python 3** (avec pip) | Programmer en Python |
| **Git** | Gérer des projets de code |

**Python :** ouvre le Terminal (**Windows + Entrée**), puis :

- tape `python3` pour lancer Python (tape `exit()` pour quitter) ;
- tape `python3 -m venv monprojet` pour créer un « environnement » :
  un dossier séparé où installer des modules avec pip sans toucher au système.
  Ensuite : `source monprojet/bin/activate`, puis `pip install nom-du-module`.

---

## 8. Si ça ne marche pas

### L'écran reste noir au démarrage

Redémarre sur la clé et choisis
**Essayer Claude OS - mode de secours (si l'écran reste noir)**.
Si ça marche comme ça, dis-le-moi : je pourrai corriger le problème.

### Le Wi‑Fi ne marche pas

Beaucoup de mini PC avec ce processeur (Intel Atom) ont une puce Wi‑Fi
qui a besoin d'un petit logiciel spécial (un « firmware ») pour fonctionner.

1. En attendant, utilise un **câble réseau** (ethernet) branché à ta box,
   ou une **petite clé Wi‑Fi USB**.
2. Ouvre le Terminal et tape ces deux commandes :
   - `lspci`
   - `lsusb`
3. Envoie-moi ce qui s'affiche (une photo de l'écran suffit).
   Je verrai le modèle de ta puce Wi‑Fi et je te dirai quoi faire.

### Les Fichiers (rustyfiles) sont lents

Sur cette puce graphique, l'appli peut dessiner ses fenêtres « à la main »
avec le processeur au lieu de la carte graphique. C'est plus lent.
Dis-le-moi : je regarderai comment l'accélérer.

### Revenir à Windows

- **Avant d'installer** (en mode Essayer) : retire la clé et redémarre. Windows est toujours là.
- **Après l'installation** : Windows est **effacé**.
  Pour le remettre, il faudrait une clé d'installation de Windows
  (que tu fabriques avec l'outil de Microsoft) et tout réinstaller.
  Sans ça, ce n'est **pas possible**.

C'est pour ça que le guide te conseille d'essayer d'abord, et de sauvegarder tes fichiers avant.
