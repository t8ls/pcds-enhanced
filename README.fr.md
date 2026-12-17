# PCDS Enhanced

[English](README.md) · [Deutsch](README.de.md) · **Français** · [Aperçu Windows 5](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.5) · [Aperçu Linux 4](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.4) · [Retours de test et questions](https://github.com/t8ls/pcds-enhanced/issues/9)

PCDS Enhanced est un fork communautaire de [Planet Crafter Dedicated Server (PCDS)](https://github.com/perara/planet-crafter-dedicated-server). L’idée : retrouver la même partie entre amis sans attendre que la personne qui l’a lancée soit en ligne. Tant que le serveur tourne, chacun peut revenir dans le monde partagé.

La bêta cible **The Planet Crafter 2.210**, build Steam **27444506**. Les joueurs rejoignent la partie avec leur **jeu Steam non modifié**.

## Ce qui change en coop

- **Eau et récoltes :** des corrections sur Prime, Skeo et Toxicity permettent aux générateurs d’algues de produire des algues récoltables.
- **Animaux et véhicules :** les animaux placés dans un abri apparaissent plus vite, les mouvements des animaux d’élevage sont transmis aux autres joueurs et un rover déployé retombe sans que quelqu’un ait besoin d’y monter.
- **Inventaires et construction :** les transferts en masse respectent les filtres des machines, notamment celui du séquenceur génétique. Si le raccordement de deux modules d’habitat fait disparaître une porte ou une fenêtre construite, le serveur restitue les matériaux.
- **Planètes :** des corrections côté serveur évitent que les règles de progression d’une planète s’appliquent par erreur à une autre.

## Héberger un serveur pour la bêta 2.210

Choisissez l’archive pour **la machine qui héberge le serveur**. Dans les deux cas, les joueurs rejoignent la partie avec le client Steam d’origine et la version du jeu correspondante.

| Solution | Pour démarrer |
| --- | --- |
| **Windows x64, ZIP portable natif** | [Aperçu Windows 5](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.5). Décompressez le ZIP dans un dossier où vous pouvez écrire et ouvrez `PCDS-Launcher.exe`. Sélectionnez le jeu installé via Steam et un dossier de données distinct. Créez un monde de test ou importez une copie JSON, puis lancez le serveur et copiez le code d’invitation. Sans WSL, Docker ni machine virtuelle. |
| **Linux x86_64, version native** | [Aperçu Linux 4](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.4). Décompressez l’archive sur l’hôte Linux et lancez `bash pcds-setup.sh`. glibc 2.35 ou ultérieure ; service système facultatif. Voir le [guide Linux en anglais](INSTALL.md) ou [en allemand](INSTALL.de.md). |
| **Machine virtuelle de développement locale** | Elle sert au développement et aux tests isolés. Ce n’est pas un mode d’installation et elle n’est incluse dans aucune archive. Voir les [options de développement et d’hébergement (anglais)](docs/platforms-and-development.md). |

**Prérequis Windows :** Windows x64, .NET Framework 4.8, l’environnement d’exécution Microsoft Visual C++ x64 et la bonne version du jeu dans votre bibliothèque Steam. Le ZIP ne contient ni fichiers du jeu ni DLL Valve. Le lanceur indique comment obtenir ou choisir localement la DLL Steamworks compatible. L’aperçu Windows 5 est destiné à la coopération via Steam, en premier plan, avec administration locale uniquement. Pas de plugins WASM tiers, de mise à jour à chaud Linux ni de connexion directe par IP. Voir le [guide de démarrage Windows (allemand)](packaging/windows/START-HERE.de.txt).

Commencez par un monde de test neuf. Pour reprendre une partie existante, importez une **copie** JSON dans un dossier distinct et gardez l’original intact. Une sauvegarde importée n’est pas forcément réutilisable dans le jeu d’origine après avoir joué sur le serveur. [L’aperçu Linux 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) reste disponible pour **TPC 2.208 / build Steam 27285103**.

Dans le [fil de retours de test](https://github.com/t8ls/pcds-enhanced/issues/9), indiquez votre plateforme, la version du paquet, le build Steam et l’étape où un problème est apparu. Retirez les codes d’invitation et les chemins personnels des journaux. Vos retours positifs sont aussi les bienvenus !

## Remerciements et licence

Merci à **perara et aux contributeurs de PCDS**, à **Miju Games** pour The Planet Crafter, et aux joueurs qui ont aidé à reproduire et à tester les correctifs. Ce projet communautaire non officiel n’est affilié ni à Miju Games ni à Valve.

[Licence et exception Steamworks](LICENSE) · [Mentions relatives aux composants tiers](THIRD_PARTY_LICENSES)
