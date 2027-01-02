# The Planet Crafter · 전용 서버 – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [프로젝트 사이트](https://t8ls.github.io/pcds-enhanced/ko/) · [최신 버전](https://github.com/t8ls/pcds-enhanced/releases/latest) · [문제 신고](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [Türkçe](README.tr.md) · [日本語](README.ja.md) · **한국어** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [체크섬](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · HTTP 및 TLS 라이브러리를 업데이트했습니다. 게임 방식과 저장 형식은 그대로입니다.

모든 플레이어가 드론 기지에서 모든 행성의 드론을 귀환시킬 수 있습니다. `!pcds drones` 명령으로 등급별 대수를 확인하세요. 아직 배정되지 않은 작업은 우선순위가 높은 요청으로 재배정됩니다. 순간이동기 목록을 다시 열면 새 순서가 표시됩니다.

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → 서버 설정 → 자동 제작기 범위 (배율) (1–10). 기본값은 1배입니다. 2배로 설정하면 자동 제작기와 T2 부화기는 40 m, T2 발사대는 30 m까지 도달합니다. 게임에 표시되는 원의 크기는 그대로입니다.

Windows 또는 Linux에서 The Planet Crafter 월드를 공유하세요. 서버가 실행 중이면 내가 오프라인일 때도 친구들이 Steam을 통해 참여할 수 있습니다.

**The Planet Crafter 2.210 · Steam 빌드 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

Windows와 Linux에서 Magnetaris의 재가동 시설이 알루미늄과 얼음은 65초, 식량은 80초마다 생산합니다. 자기 도구의 광선이 켜져 있는 동안 물체가 움직입니다. 낙뢰 피해와 플라스마 수집도 수정했습니다. [시설 안내](docs/MAGNETARIS.md)

## 13개 언어 · The Planet Crafter 2.210

런처는 게임 인터페이스와 동일한 13개 언어를 지원합니다. 기본 언어는 영어입니다. 서버가 실행 중일 때도 창 상단에서 언어를 바꿀 수 있습니다. 열어 둔 탭과 저장하지 않은 변경 사항은 유지됩니다.

`Languages` 폴더에 UTF-8로 인코딩한 JSON 파일을 추가하고 언어 목록을 다시 여세요. 번역이 없는 항목은 영어로 표시됩니다. 서버 로그와 Windows 대화 상자의 언어는 바뀌지 않습니다. [안내서 (EN)](packaging/windows/MUI-WORLDS.md)

### 월드 → 고급 월드 관리

서버를 중지하면 체크포인트를 만들거나 백업을 복원할 수 있습니다. 체크포인트를 별도의 월드로 불러올 수도 있습니다.

> 저장 데이터 전송은 실험 기능입니다. 백업을 별도로 보관하고 테스트용 복사본만 사용하세요. Prime에서 두 플레이어의 데이터를 게임으로 옮겼다가 서버로 되돌리는 테스트에서 두 사람의 아이템은 유지됐지만 게임이 호스트 ID를 0으로 초기화해 서버가 다른 플레이어를 호스트로 지정했습니다.

## 협동 플레이 개선 사항

Prime, Skeo, Toxicity에서 조류가 자라는 문제와 동물 표시 오류, 탑승 전까지 로버가 공중에 떠 있는 문제를 수정했습니다. 기계로 아이템을 전송할 때 필터가 적용되며 모듈을 연결할 때 제거된 문과 창문의 재료를 돌려받습니다. 진행 조건은 행성별로 적용됩니다.

## 설치

해당 버전의 Steam 게임을 직접 설치해야 합니다. 게임 파일과 Valve 라이브러리는 포함되어 있지 않습니다. 업데이트 전에 게임을 저장하고 서버를 중지한 다음 데이터 폴더를 백업하세요.

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. .NET Framework 4.8과 Visual C++ x64 런타임을 설치하세요. 쓰기 권한이 있는 새 폴더에 ZIP 파일을 풀고 `PCDS-Launcher.exe`를 실행하세요.
2. Steam 게임 폴더와 별도의 데이터 폴더를 선택하세요. 해당 폴더의 설정을 불러와 적용한 뒤 테스트 월드를 시작하세요. 초대 코드는 참여자에게만 알려 주고 런처는 계속 열어 두세요.

**서버 설정 → 폴더 설정 불러오기 → 적용 → 개요 → 시작**

런처의 안내에 따라 Steamworks 로더를 찾으세요. 서버 관리는 로컬에서만 가능합니다. Windows 버전은 타사 WASM 플러그인과 실행 중 업데이트를 지원하지 않습니다.

[안내서 (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · 서버 설정 / 개요</summary>

![서버 설정](https://t8ls.github.io/pcds-enhanced/launcher-ko-1.png)

![개요](https://t8ls.github.io/pcds-enhanced/launcher-ko-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

glibc 2.35 이상이 필요합니다. 새 디렉터리에 ZIP 파일을 풀고 일반 사용자로 `bash pcds-setup.sh` 명령을 실행하세요. 필요한 경우 시스템 서비스로 등록할 수 있습니다.

[안내서 (EN)](INSTALL.md) · [안내서 (DE)](INSTALL.de.md)

## 자주 묻는 질문

**친구들도 모드를 설치해야 하나요?**

같은 버전의 기본 Steam 클라이언트로 참여할 수 있습니다. Windows에서는 Steam 초대를 사용합니다. IP 주소를 통한 직접 접속은 지원하지 않습니다.

**기존 저장 데이터를 사용할 수 있나요?**

별도의 데이터 폴더에 JSON 복사본을 가져오세요. 게임의 저장 폴더를 서버와 공유하지 마세요.

**아무도 없을 때 월드를 일시 정지할 수 있나요?**

플레이어가 없으면 일시 정지 · 이 옵션을 켜면 월드의 시간이 멈춥니다. 서버에는 계속 접속할 수 있습니다.

## [문제 신고](https://github.com/t8ls/pcds-enhanced/issues/new)

운영 체제, 버전, 행성, 문제 재현 단계를 알려 주세요. 초대 코드와 개인 경로는 가려 주세요.

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## 라이선스

perara와 PCDS 기여자의 작업을 기반으로 한 비공식 커뮤니티 프로젝트입니다. Miju Games 및 Valve와 관련이 없습니다.

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [라이선스](LICENSE) · [타사 소프트웨어 고지](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
