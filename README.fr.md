# PCDS Enhanced

[English](README.md) · [Deutsch](README.de.md) · **Français** · [Aperçu Linux 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) · [Retours de test et questions](https://github.com/t8ls/pcds-enhanced/issues/9)

PCDS Enhanced est un fork communautaire de [Planet Crafter Dedicated Server (PCDS)](https://github.com/perara/planet-crafter-dedicated-server). L’idée : retrouver la même partie entre amis sans attendre que la personne qui l’a lancée soit en ligne. Tant que le serveur tourne, chacun peut revenir dans le monde partagé.

La bêta cible **The Planet Crafter 2.208**, build Steam **27285103**. Les joueurs rejoignent la partie avec leur **jeu Steam non modifié**.

## Ce qui change en coop

- **Eau et récoltes :** des corrections sur Prime, Skeo et Toxicity permettent aux générateurs d’algues de produire des algues récoltables.
- **Animaux et véhicules :** les animaux placés dans un abri apparaissent plus vite, les mouvements des animaux d’élevage sont transmis aux autres joueurs et un rover déployé retombe sans que quelqu’un ait besoin d’y monter.
- **Inventaires et construction :** les transferts en masse respectent les filtres des machines, notamment celui du séquenceur génétique. Si le raccordement de deux modules d’habitat fait disparaître une porte ou une fenêtre construite, le serveur restitue les matériaux.
- **Planètes :** des corrections côté serveur évitent que les règles de progression d’une planète s’appliquent par erreur à une autre.

## Essayer la bêta 2.208

Sous Linux : **décompressez l’archive → lancez `bash pcds-setup.sh` → rejoignez la partie via Steam**. Le [guide (anglais)](INSTALL.md) explique comment choisir les fichiers du jeu, copier une sauvegarde et installer, si besoin, un service système. [Téléchargez l’aperçu Linux 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) et décompressez l’archive dans un nouveau dossier.

Envie de retrouver votre monde entre amis même quand la personne qui a lancé la partie est hors ligne ? Essayez l'aperçu Linux 2 sur un nouveau monde de test. Pour rejoindre la partie, le jeu Steam non modifié suffit.

| À tester | État actuel |
| --- | --- |
| **Linux x86_64** | [L’aperçu 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) est compilé sous **Ubuntu 22.04** et inclut l’assistant. [L’ancien aperçu 1](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1) nécessite glibc 2.39 ou plus récent. |
| **Plateforme de lancement T2** | Fabrique la fusée sur la plateforme et la lance automatiquement. Testé avec des fusées à oxygène, une plateforme bloquée et un redémarrage. |
| **Coop via Steam** | Le nouveau paquet a chargé un monde importé en tant que service système et a émis un code Steam. Il reste à confirmer sur cette version la connexion, la sauvegarde, le redémarrage et la reconnexion. L'hôte doit installer The Planet Crafter **2.208** (build Steam **27285103**) localement. |
| **Suivi du niveau de l'eau** | Facultatif. Le nouvel assistant lit les quatre surfaces d’eau manquantes de Prime, Skeo et Toxicity dans vos fichiers locaux du jeu 2.208. Les tables extraites et les réglages du serveur ne sont pas inclus. |
| **Windows x64 natif** | ZIP portable en cours de préparation ; aucun téléchargement disponible. |

Consultez le guide d'installation [en anglais](INSTALL.md) ou [en allemand](INSTALL.de.md). Dans le [fil de retours de test](https://github.com/t8ls/pcds-enhanced/issues/9), indiquez votre distribution, l'identifiant du paquet et l'étape où vous avez rencontré un problème. Dites-nous aussi si tout fonctionne !

**Sauvegardes existantes :** testez sur une **copie**, dans un dossier de données séparé, et gardez l’original intact. Le fait qu’une sauvegarde s’ouvre sur le serveur ne garantit pas qu’elle pourra être réutilisée dans le jeu d’origine après avoir joué sur le serveur.

## Remerciements et licence

Merci à **perara et aux contributeurs de PCDS**, à **Miju Games** pour The Planet Crafter, et aux joueurs qui ont aidé à reproduire et à tester les correctifs. Ce projet communautaire non officiel n’est affilié ni à Miju Games ni à Valve.

[Licence et exception Steamworks](LICENSE) · [Mentions relatives aux composants tiers](THIRD_PARTY_LICENSES)
