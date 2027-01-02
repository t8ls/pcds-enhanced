# The Planet Crafter · Serwer dedykowany – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [Strona projektu](https://t8ls.github.io/pcds-enhanced/pl/) · [Najnowsza wersja](https://github.com/t8ls/pcds-enhanced/releases/latest) · [Zgłoś problem](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · **Polski** · [Русский](README.ru.md) · [Italiano](README.it.md) · [Türkçe](README.tr.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [Sumy kontrolne](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · Zaktualizowano biblioteki HTTP i TLS. Mechanika gry i formaty zapisu pozostają bez zmian.

Każdy gracz może przywołać drony ze wszystkich planet ze stacji dronów. `!pcds drones` pokazuje liczby według poziomu. Pilniejsze zlecenia mogą przejąć nieprzydzielone zadania. Otwórz ponownie listę teleporterów, aby zobaczyć nową kolejność.

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → Ustawienia serwera → Zasięg autokonstruktora (×) (1–10). Domyślnie 1×. Przy 2× autokonstruktor i inkubator T2 sięgają 40 m, a platforma startowa T2 30 m. Okrąg w grze się nie zmienia.

Uruchom wspólny świat The Planet Crafter w systemie Windows lub Linux. Dopóki serwer działa, znajomi mogą dołączyć przez Steam nawet wtedy, gdy jesteś offline.

**The Planet Crafter 2.210 · Wersja Steam 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

Na Windows i Linuksie ponownie uruchomione instalacje na Magnetaris produkują aluminium i lód w 65 sekund, a żywność w 80. Narzędzie magnetyczne przesuwa obiekty przy aktywnej wiązce. Poprawiono obrażenia od piorunów i zbieranie plazmy. [Poradnik instalacji na Magnetaris](docs/MAGNETARIS.md)

## 13 języków · The Planet Crafter 2.210

Program obsługuje wszystkie 13 języków interfejsu gry. Domyślnie używa angielskiego. Zmień język u góry okna bez ponownego uruchamiania serwera i utraty niezapisanych zmian.

Dodaj pliki JSON w kodowaniu UTF-8 do folderu `Languages` i ponownie otwórz listę. Brakujące teksty pojawią się po angielsku. Dzienniki serwera i okna systemu Windows zachowują własny język. [Poradnik (EN)](packaging/windows/MUI-WORLDS.md)

### Światy → Zaawansowane zarządzanie światami

Po zatrzymaniu serwera możesz tworzyć punkty kontrolne, przywracać kopie zapasowe lub wczytać punkt kontrolny jako osobny świat.

> Przenoszenie zapisów jest eksperymentalne. Testuj tylko na kopiach i zachowaj oddzielną kopię zapasową. Po przeniesieniu świata z serwera do gry i z powrotem na Prime obaj gracze zachowali ekwipunek, ale gra wyzerowała identyfikator gospodarza i serwer przypisał tę rolę drugiemu graczowi.

## Zmiany w grze wieloosobowej

Poprawiliśmy wzrost glonów na Prime, Skeo i Toxicity, widoczność zwierząt i opadanie nowo ustawionych łazików. Przenoszenie przedmiotów uwzględnia filtry maszyn. Przy łączeniu modułów serwer zwraca koszt usuniętych drzwi i okien. Każda planeta zachowuje własne reguły postępu.

## Instalacja

Potrzebujesz własnej instalacji gry ze Steam we wskazanej wersji. Pakiet nie zawiera plików gry ani bibliotek Valve. Przed aktualizacją zapisz świat, zatrzymaj serwer i zrób kopię folderu danych.

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. Zainstaluj .NET Framework 4.8 i środowisko uruchomieniowe Visual C++ x64. Rozpakuj ZIP do nowego folderu z prawem zapisu i otwórz `PCDS-Launcher.exe`.
2. Wskaż folder gry Steam i osobny folder danych. Wczytaj ustawienia folderu, zastosuj je i uruchom świat testowy. Przekaż kod zaproszenia prywatnie i zostaw program otwarty.

**Ustawienia serwera → Wczytaj ustawienia folderu → Zastosuj → Przegląd → Uruchom**

Program pomoże znaleźć moduł ładujący Steamworks. Serwerem można zarządzać tylko lokalnie. Wersja dla Windows nie obsługuje zewnętrznych wtyczek WASM ani aktualizacji w trakcie pracy.

[Poradnik (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · Ustawienia serwera / Przegląd</summary>

![Ustawienia serwera](https://t8ls.github.io/pcds-enhanced/launcher-pl-1.png)

![Przegląd](https://t8ls.github.io/pcds-enhanced/launcher-pl-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

Wymagana jest biblioteka glibc 2.35 lub nowsza. Rozpakuj ZIP do nowego katalogu i uruchom `bash pcds-setup.sh` jako zwykły użytkownik. Usługa systemowa jest opcjonalna.

[Poradnik (EN)](INSTALL.md) · [Poradnik (DE)](INSTALL.de.md)

## Częste pytania

**Czy trzeba instalować mody?**

Wystarczy standardowy klient Steam z tą samą wersją gry. W Windows gracze dołączają przez zaproszenie Steam. Połączenie bezpośrednio przez IP nie jest obsługiwane.

**Czy mogę użyć istniejącego zapisu?**

Zaimportuj kopię JSON do oddzielnego folderu danych. Nie używaj folderu zapisów gry jako folderu serwera.

**Czy można wstrzymać pusty świat?**

Wstrzymaj bez graczy · Włącz tę opcję, aby zatrzymać czas w świecie. Serwer nadal przyjmuje połączenia.

## [Zgłoś problem](https://github.com/t8ls/pcds-enhanced/issues/new)

Podaj system, wersję gry, planetę i kroki potrzebne do odtworzenia błędu. Usuń kody zaproszeń i prywatne ścieżki.

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## Licencja

Nieoficjalny projekt społeczności oparty na pracy perara i współtwórców PCDS. Projekt nie jest powiązany z Miju Games ani Valve.

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [Licencja](LICENSE) · [Informacje o komponentach zewnętrznych](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
