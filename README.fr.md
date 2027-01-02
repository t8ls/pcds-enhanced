# Serveur dédié The Planet Crafter pour Windows et Linux – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [Site du projet](https://t8ls.github.io/pcds-enhanced/fr/) · [Dernière version](https://github.com/t8ls/pcds-enhanced/releases/latest) · [Signaler un problème](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · **Français** · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [Türkçe](README.tr.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [Retours de test et questions](https://github.com/t8ls/pcds-enhanced/issues/9)

**0.9.2.6 Beta 6** · Mise à jour des bibliothèques HTTP et TLS. Le gameplay et les formats de sauvegarde restent inchangés.

Chaque joueur peut rappeler les drones de toutes les planètes depuis une station. `!pcds drones` affiche les effectifs par niveau. Les demandes prioritaires peuvent récupérer les tâches non attribuées. Rouvrez la liste des téléporteurs pour voir le nouvel ordre.

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → Options du serveur → Portée de fabrication auto (×) (1–10). Par défaut 1×. À 2×, les fabricants automatiques et l’incubateur T2 atteignent 40 m, la plateforme de lancement T2 atteint 30 m. Le cercle en jeu reste inchangé.

PCDS Enhanced est un fork communautaire de [Planet Crafter Dedicated Server (PCDS)](https://github.com/perara/planet-crafter-dedicated-server). L’idée : retrouver la même partie entre amis sans attendre que la personne qui l’a lancée soit en ligne. Tant que le serveur tourne, chacun peut revenir dans le monde partagé.

**Magnetaris**

Sous Windows et Linux, les installations réactivées sur Magnetaris produisent de nouveau. Comptez 65 secondes pour l’aluminium et la glace, 80 pour la nourriture. L’outil magnétique déplace les objets tant que le rayon est actif. Les dégâts de foudre et la collecte de plasma ont été corrigés. [Guide des installations](docs/MAGNETARIS.md)

## Les 13 langues de The Planet Crafter 2.210

Le lanceur Windows propose toutes les langues de l’interface du jeu. Il démarre en anglais. Choisissez votre langue en haut de la fenêtre, même si le serveur tourne. Vous gardez votre onglet et vos modifications en cours.

**Anglais, allemand, français, espagnol, portugais du Brésil, polonais, russe, italien, turc, japonais, coréen, chinois simplifié et chinois traditionnel.**

Ajoutez un fichier JSON UTF-8 au dossier Languages et rouvrez la liste des langues. Les textes manquants apparaissent en anglais. Les journaux du serveur et les boîtes de dialogue Windows conservent leur propre langue.

Une fois le serveur arrêté, ouvrez Mondes pour créer des points de contrôle, restaurer une sauvegarde ou charger un point de contrôle dans un monde distinct. [Langues et gestion des mondes (EN)](packaging/windows/MUI-WORLDS.md)

> [!WARNING]
> Transfert expérimental des sauvegardes. Utilisez uniquement des copies de test. Sur Prime, les inventaires des deux joueurs ont été conservés, mais le jeu a remis à zéro l’identifiant de l’hôte. Le serveur a alors attribué ce rôle à l’autre joueur. Conservez une sauvegarde indépendante.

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
| **Windows x64, ZIP portable natif** | [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip). Décompressez le ZIP dans un dossier où vous pouvez écrire et ouvrez `PCDS-Launcher.exe`. Sélectionnez le jeu installé via Steam et un dossier de données distinct. Créez un monde de test ou importez une copie JSON, puis lancez le serveur et copiez le code d’invitation. Sans WSL, Docker ni machine virtuelle. |
| **Linux x86_64, version native** | [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip). Décompressez l’archive sur l’hôte Linux et lancez `bash pcds-setup.sh`. glibc 2.35 ou ultérieure ; service système facultatif. Voir le [guide Linux en anglais](INSTALL.md) ou [en allemand](INSTALL.de.md). |
| **Machine virtuelle de développement locale** | Elle sert au développement et aux tests isolés. Ce n’est pas un mode d’installation et elle n’est incluse dans aucune archive. Voir les [options de développement et d’hébergement (anglais)](docs/platforms-and-development.md). |

**Prérequis Windows :** Windows x64, .NET Framework 4.8, l’environnement d’exécution Microsoft Visual C++ x64 et la bonne version du jeu dans votre bibliothèque Steam. Le ZIP ne contient ni fichiers du jeu ni DLL Valve. Le lanceur indique comment obtenir ou choisir localement la DLL Steamworks compatible. Le serveur Windows est destiné à la coopération via Steam, en premier plan, avec administration locale uniquement. Pas de plugins WASM tiers, de mise à jour à chaud Linux ni de connexion directe par IP. Voir le [guide de démarrage Windows (allemand)](packaging/windows/START-HERE.de.txt).

Commencez par un monde de test neuf. Pour reprendre une partie existante, importez une **copie** JSON dans un dossier distinct et gardez l’original intact. Une sauvegarde importée n’est pas forcément réutilisable dans le jeu d’origine après avoir joué sur le serveur. [L’aperçu Linux 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) reste disponible pour **TPC 2.208 / build Steam 27285103**.

Dans le [fil de retours de test](https://github.com/t8ls/pcds-enhanced/issues/9), indiquez votre plateforme, la version du paquet, le build Steam et l’étape où un problème est apparu. Retirez les codes d’invitation et les chemins personnels des journaux. Vos retours positifs sont aussi les bienvenus !

## Questions fréquentes

**Faut-il installer un mod pour jouer ?**

Vos amis utilisent le client Steam standard. Sous Windows, le serveur utilise les invitations Steam et ne prend pas en charge les connexions directes par IP.

**Puis-je reprendre une sauvegarde ?**

Conservez l’original et importez une copie JSON dans un dossier de données distinct. Le retour au jeu d’origine après une partie sur le serveur n’est pas garanti.

**Le monde peut-il se mettre en pause quand le serveur est vide ?**

Oui. Activez « Pause sans joueurs » dans le lanceur Windows. Le temps de jeu s’arrête et le serveur reste accessible.

<details>
<summary>Windows · Options du serveur / Vue d’ensemble</summary>

Lanceur Windows en français avec chemins d’exemple. Ouvrez l’image pour l’agrandir.

![Options du serveur](https://t8ls.github.io/pcds-enhanced/launcher-fr-1.png)

![Vue d’ensemble](https://t8ls.github.io/pcds-enhanced/launcher-fr-0.png)

</details>

## Remerciements et licence

Merci à **perara et aux contributeurs de PCDS**, à **Miju Games** pour The Planet Crafter, et aux joueurs qui ont aidé à reproduire et à tester les correctifs. Ce projet communautaire non officiel n’est affilié ni à Miju Games ni à Valve.

[Licence et exception Steamworks](LICENSE) · [Mentions relatives aux composants tiers](THIRD_PARTY_LICENSES)
