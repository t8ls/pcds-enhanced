# The Planet Crafter · Server dedicato – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [Sito del progetto](https://t8ls.github.io/pcds-enhanced/it/) · [Ultima versione](https://github.com/t8ls/pcds-enhanced/releases/latest) · [Segnala un problema](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · **Italiano** · [Türkçe](README.tr.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [Codici di verifica](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · Librerie HTTP e TLS aggiornate. Meccaniche di gioco e formati di salvataggio invariati.

Ogni giocatore può richiamare i droni su tutti i pianeti dalla stazione. `!pcds drones` mostra il numero per livello. Le richieste prioritarie possono ottenere incarichi non ancora assegnati. Riapri la lista dei teletrasporti per vedere il nuovo ordine.

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → Impostazioni server → Raggio di creazione auto. (×) (1–10). Valore predefinito 1×. Con 2×, il fabbricatore automatico e l’incubatrice T2 raggiungono 40 m, la piattaforma di lancio T2 30 m. Il cerchio nel gioco resta invariato.

Ospita un mondo condiviso di The Planet Crafter su Windows o Linux. Finché il server è attivo, gli amici possono entrare tramite Steam anche quando sei offline.

**The Planet Crafter 2.210 · Build Steam 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

Su Windows e Linux gli impianti riattivati su Magnetaris producono alluminio e ghiaccio in 65 secondi e cibo in 80. Lo strumento magnetico sposta gli oggetti mentre il raggio è attivo. Corretti i danni da fulmine e la raccolta del plasma. [Guida agli impianti](docs/MAGNETARIS.md)

## 13 lingue · The Planet Crafter 2.210

Il launcher offre tutte le 13 lingue dell’interfaccia del gioco. Al primo avvio è in inglese. Cambia lingua in alto senza riavviare il server né perdere le modifiche in corso.

Aggiungi file JSON UTF-8 alla cartella `Languages` e riapri l’elenco. I testi mancanti appaiono in inglese. I registri del server e le finestre di Windows mantengono la propria lingua. [Guida (EN)](packaging/windows/MUI-WORLDS.md)

### Mondi → Gestione avanzata dei mondi

A server fermo puoi creare punti di controllo, ripristinare backup o caricare un punto di controllo come mondo separato.

> I trasferimenti sono sperimentali. Usa solo copie di prova e conserva un backup separato. In un test di andata e ritorno su Prime con due giocatori, gli inventari sono rimasti intatti, ma il gioco ha azzerato l’ID dell’host e il server ha assegnato il ruolo all’altro giocatore.

## Novità per il gioco cooperativo

Abbiamo corretto la crescita delle alghe su Prime, Skeo e Toxicity, la visibilità degli animali e un errore che lasciava i rover sospesi in aria finché qualcuno non saliva a bordo. I trasferimenti rispettano i filtri delle macchine. Unendo i moduli recuperi il costo delle porte e finestre rimosse. Ogni pianeta mantiene le sue regole di progressione.

## Installazione

Serve una propria installazione Steam della versione indicata. I file del gioco e le librerie Valve sono esclusi. Prima di aggiornare, salva, arresta il server e fai un backup della cartella dati.

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. Installa .NET Framework 4.8 e il runtime Visual C++ x64. Estrai lo ZIP in una nuova cartella con accesso in scrittura e apri `PCDS-Launcher.exe`.
2. Seleziona la cartella del gioco Steam e una cartella dati separata. Carica le impostazioni della cartella, applicale e avvia un mondo di prova. Invia il codice di invito in privato e lascia aperto il launcher.

**Impostazioni server → Carica impostazioni cartella → Applica → Panoramica → Avvia**

Il launcher ti aiuta a trovare il loader di Steamworks. La gestione è locale. Su Windows non sono supportati i plugin WASM di terze parti né gli aggiornamenti a caldo.

[Guida (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · Impostazioni server / Panoramica</summary>

![Impostazioni server](https://t8ls.github.io/pcds-enhanced/launcher-it-1.png)

![Panoramica](https://t8ls.github.io/pcds-enhanced/launcher-it-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

Usa glibc 2.35 o successiva. Estrai lo ZIP in una nuova directory ed esegui `bash pcds-setup.sh` come utente normale. Il servizio di sistema è facoltativo.

[Guida (EN)](INSTALL.md) · [Guida (DE)](INSTALL.de.md)

## Domande frequenti

**Serve una mod?**

Usa il client Steam standard della stessa versione. Su Windows si entra tramite invito Steam. La connessione diretta via IP non è supportata.

**Posso usare un salvataggio esistente?**

Importa una copia JSON in una cartella dati separata. Non usare la cartella dei salvataggi del gioco come cartella del server.

**Posso mettere in pausa il mondo vuoto?**

Pausa se non ci sono giocatori · Attiva questa opzione per fermare il tempo nel mondo e lasciare il server raggiungibile.

## [Segnala un problema](https://github.com/t8ls/pcds-enhanced/issues/new)

Indica sistema operativo, versione, pianeta e passaggi per riprodurre il problema. Nascondi codici di invito e percorsi privati.

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## Licenza

Progetto non ufficiale della comunità basato sul lavoro di perara e dei collaboratori di PCDS, senza affiliazione con Miju Games o Valve.

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [Licenza](LICENSE) · [Note di terze parti](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
