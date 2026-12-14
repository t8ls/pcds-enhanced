# PCDS Enhanced

[English](README.md) · [Deutsch](README.de.md) · **Français** · [Aperçu pour la version 2.208](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1) · [Retours de test et questions](https://github.com/t8ls/pcds-enhanced/issues/9)

PCDS Enhanced est un fork communautaire de [Planet Crafter Dedicated Server (PCDS)](https://github.com/perara/planet-crafter-dedicated-server). L’idée : retrouver la même partie entre amis sans attendre que la personne qui l’a lancée soit en ligne. Tant que le serveur tourne, chacun peut revenir dans le monde partagé.

La bêta cible **The Planet Crafter 2.208**, build Steam **27285103**. Les joueurs rejoignent la partie avec leur **jeu Steam non modifié**.

## Ce qui change en coop

- **Eau et récoltes :** des corrections sur Prime, Skeo et Toxicity permettent aux générateurs d’algues de produire des algues récoltables.
- **Animaux et véhicules :** les animaux placés dans un abri apparaissent plus vite, les mouvements des animaux d’élevage sont transmis aux autres joueurs et un rover déployé retombe sans que quelqu’un ait besoin d’y monter.
- **Inventaires et construction :** les transferts en masse respectent les filtres des machines, notamment celui du séquenceur génétique. Si le raccordement de deux modules d’habitat fait disparaître une porte ou une fenêtre construite, le serveur restitue les matériaux.
- **Planètes :** des corrections côté serveur évitent que les règles de progression d’une planète s’appliquent par erreur à une autre.

## Premiers pas

1. Téléchargez l’[aperçu Linux x86_64 pour la version 2.208](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1), prévu pour **glibc 2.39 ou plus récent**. Les sommes de contrôle sont fournies.
2. Suivez le [guide d’installation (anglais)](INSTALL.md) ou sa [version allemande](INSTALL.de.md) pour vérifier le téléchargement et lancer un monde de test. L’hôte doit disposer d’une copie locale du jeu à la version indiquée. Les fichiers du jeu et les données extraites ne sont pas inclus.
3. Partagez vos résultats dans le [fil de retours de test](https://github.com/t8ls/pcds-enhanced/issues/9). Le binaire de cet aperçu démarre ; le lancement d’un monde, la sauvegarde et la reconnexion via Steam restent à vérifier pour ce paquet.

Un **ZIP portable natif pour Windows x64** et une **archive Linux x86_64 pour davantage de distributions** sont en préparation. L’aperçu Linux n’est pas un programme Windows.

**Sauvegardes existantes :** testez sur une **copie**, dans un dossier de données séparé, et gardez l’original intact. Le fait qu’une sauvegarde s’ouvre sur le serveur ne garantit pas qu’elle pourra être réutilisée dans le jeu d’origine après avoir joué sur le serveur.

## Remerciements et licence

Merci à **perara et aux contributeurs de PCDS**, à **Miju Games** pour The Planet Crafter, et aux joueurs qui ont aidé à reproduire et à tester les correctifs. Ce projet communautaire non officiel n’est affilié ni à Miju Games ni à Valve.

[Licence et exception Steamworks](LICENSE) · [Mentions relatives aux composants tiers](THIRD_PARTY_LICENSES)
