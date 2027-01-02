# The Planet Crafter · Servidor dedicado – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [Site do projeto](https://t8ls.github.io/pcds-enhanced/pt-br/) · [Versão mais recente](https://github.com/t8ls/pcds-enhanced/releases/latest) · [Relatar problema](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · **Português (Brasil)** · [Polski](README.pl.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [Türkçe](README.tr.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [Somas de verificação](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · Bibliotecas HTTP e TLS atualizadas. A jogabilidade e os formatos de salvamento permanecem iguais.

Qualquer jogador pode chamar de volta os drones de todos os planetas pela estação. `!pcds drones` mostra o total por nível. Pedidos prioritários podem assumir tarefas ainda sem drone. Reabra a lista de teletransportadores para ver a nova ordem.

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → Opções do servidor → Alcance da fabricação auto. (×) (1–10). Padrão 1×. Com 2×, o fabricante automático e a incubadora T2 alcançam 40 m e a plataforma de lançamento T2 alcança 30 m. O círculo no jogo não muda.

Hospede um mundo compartilhado de The Planet Crafter no Windows ou Linux. Enquanto o servidor estiver ativo, seus amigos podem entrar pelo Steam mesmo quando você estiver offline.

**The Planet Crafter 2.210 · Versão Steam 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

No Windows e no Linux, as instalações reativadas de Magnetaris produzem alumínio e gelo em 65 segundos e comida em 80. A ferramenta magnética move objetos enquanto o feixe está ativo. Corrigimos o dano de raios e a coleta de plasma. [Guia das instalações](docs/MAGNETARIS.md)

## 13 idiomas · The Planet Crafter 2.210

O inicializador oferece os 13 idiomas da interface do jogo. Ele abre em inglês. Troque o idioma no topo da janela sem reiniciar o servidor nem perder alterações pendentes.

Adicione arquivos JSON em UTF-8 à pasta `Languages` e reabra a lista. Textos ausentes aparecem em inglês. Os registros do servidor e as caixas de diálogo do Windows mantêm o próprio idioma. [Guia (EN)](packaging/windows/MUI-WORLDS.md)

### Mundos → Gerenciar mundos (avançado)

Com o servidor parado, crie pontos de controle, restaure backups ou carregue um ponto de controle como um mundo separado.

> As transferências são experimentais. Teste apenas com cópias e mantenha um backup separado. Em um teste de ida e volta com dois jogadores em Prime, os inventários foram preservados, mas o jogo zerou o ID do anfitrião e o servidor passou a função para o outro jogador.

## Melhorias no modo cooperativo

Corrigimos o cultivo de algas em Prime, Skeo e Toxicity, a exibição dos animais e um erro que deixava o veículo no ar até alguém entrar. As transferências respeitam os filtros das máquinas. Ao unir módulos, você recebe de volta o custo de portas e janelas removidas. Cada planeta mantém suas regras de progressão.

## Instalação

É preciso ter a versão indicada do jogo instalada pelo Steam. Os arquivos do jogo e as bibliotecas da Valve não estão incluídos. Antes de atualizar, salve, pare o servidor e faça backup da pasta de dados.

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. Instale o .NET Framework 4.8 e o runtime do Visual C++ x64. Extraia o ZIP em uma pasta nova com permissão de gravação e abra `PCDS-Launcher.exe`.
2. Selecione a pasta do jogo no Steam e uma pasta de dados separada. Carregue as configurações da pasta, aplique as mudanças e inicie um mundo de teste. Envie o código de convite em particular e mantenha o inicializador aberto.

**Opções do servidor → Carregar ajustes da pasta → Aplicar → Visão geral → Iniciar**

O inicializador ajuda a localizar o carregador do Steamworks. A administração é local. No Windows não há suporte a plug-ins WASM de terceiros nem a atualizações com o servidor em execução.

[Guia (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · Opções do servidor / Visão geral</summary>

![Opções do servidor](https://t8ls.github.io/pcds-enhanced/launcher-pt-BR-1.png)

![Visão geral](https://t8ls.github.io/pcds-enhanced/launcher-pt-BR-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

Use glibc 2.35 ou superior. Extraia o ZIP em um diretório novo e execute `bash pcds-setup.sh` como usuário comum. O serviço do sistema é opcional.

[Guia (EN)](INSTALL.md) · [Guia (DE)](INSTALL.de.md)

## Perguntas frequentes

**Preciso instalar algum mod?**

Use o cliente padrão do Steam na mesma versão. No Windows, entre por convite do Steam. A conexão direta por IP não está disponível.

**Posso usar um jogo salvo?**

Importe uma cópia JSON em uma pasta de dados separada. Mantenha os arquivos do servidor fora da pasta de jogos salvos.

**Dá para pausar quando não há jogadores?**

Pausar sem jogadores · Ative esta opção para pausar o tempo do mundo e manter o servidor disponível para novas conexões.

## [Relatar problema](https://github.com/t8ls/pcds-enhanced/issues/new)

Informe o sistema operacional, a versão, o planeta e os passos para reproduzir o problema. Oculte códigos de convite e caminhos pessoais.

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## Licença

Projeto comunitário não oficial baseado no trabalho de perara e dos colaboradores do PCDS. Sem vínculo com a Miju Games ou a Valve.

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [Licença](LICENSE) · [Avisos de terceiros](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
