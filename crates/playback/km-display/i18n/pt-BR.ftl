# O que a televisão diz.
#
# Tradução de `en.ftl`, que é onde toda mensagem é escrita primeiro.
#
# **Todo caractere aqui precisa existir na fonte embutida**, que só cobre o latino. O teste é
# `every_message_is_drawable`.
#
# **Estas palavras são lidas do sofá.** Curto vence completo: uma frase que precisa encolher dois
# degraus para caber é uma frase que ninguém lê nos quatro segundos em que fica na tela.

## O teclado
#
# Os dígitos não estão aqui de propósito — o português conta com os mesmos algarismos.
#
# `CLR` e `OK` ficam como estão: são as palavras impressas em todo teclado numérico de aparelho de
# karaokê, e traduzir `OK` para `ENTRA` seria menos legível, não mais.

keypad-clear = CLR
keypad-submit = OK

## O Menu da janela

menu-button = Menu
menu-choose-songs = Escolher músicas
menu-install-package = Instalar pacotes
menu-set-up = Configurar a máquina

## A barra de controles

# Estas palavras são impressas em botões estreitos: a tira tem `STRIP_ASPECT` de largura por altura,
# e `MELODIA` já é a mais comprida que cabe. Curto vence exato.
transport-pause = PAUSA
transport-back = -10s
transport-forward = +10s
transport-next = PULAR
transport-again = REPETIR
transport-queue = FILA
transport-key-down = TOM -
transport-key-up = TOM +
transport-melody = MELODIA
transport-play = TOCAR
transport-tempo-down = RITMO -
transport-tempo-up = RITMO +
transport-songs = MÚSICAS
transport-settings = CONFIGURAÇÕES

## A tela de espera

idle-prompt = Digite o número da música
catalog-empty = Nenhuma música instalada
catalog-summary = { $songs ->
    [0] { $songs_display } músicas
    [one] { $songs_display } música
   *[other] { $songs_display } músicas
 } · { $packages ->
    [0] { $packages_display } pacotes
    [one] { $packages_display } pacote
   *[other] { $packages_display } pacotes
 }

## Um problema permanente

notice-faults = { $count ->
    [0] { $count } problemas
    [one] { $count } problema
   *[other] { $count } problemas
 }: { $areas }
fault-packages = pacotes
fault-sound = som

## O aviso de modo de desenvolvimento

developer-debugging = MODO DEPURAÇÃO ATIVADO
developer-console = CONSOLE DEV ATIVADO

## A fila

queue-heading = Fila
queue-waiting = { $count ->
    [0] { $count } músicas esperando
    [one] { $count } música esperando
   *[other] { $count } músicas esperando
 }
queue-requests = { $count ->
    [0] mais { $count } pedidas
    [one] mais { $count } pedida
   *[other] mais { $count } pedidas
 }
queue-empty = A fila está vazia. Digite o número de uma música
queue-overflow = e mais { $count }
queue-wait-minutes = ~{ $minutes } min
queue-wait-soon = < 1 min

## Enquanto uma música toca

next-up = a seguir: { $title }
announce-singer = Quem canta: { $singer }
no-lyrics = (esta música não tem letra)

## Os distintivos sobre a música

badge-key = tom { $semitones }
badge-tempo = ritmo { $ratio }x
badge-melody = melodia
badge-lyrics-hidden = sem letra

## O medidor de quadros

frames-heading = QUADROS
frames-measuring = medindo...
frames-draw = desenho
frames-present = envio
frames-interval = intervalo
frames-starved = sem dados
frames-dropped = perdidos
frames-late = atrasados
frames-xruns = falhas

## A música sob o medidor de quadros

song-heading = MÚSICA
song-kind-midi = midi, { $tracks } trilhas
song-kind-video = vídeo
song-kind-cdg = mp3+g
song-kind-ultrastar = ultrastar
song-kind-lrc = lrc

song-position = posição
song-gain = ganho
song-levelled = nivelado
song-levelled-package = pac { $lufs } LUFS
song-levelled-events = midi { $db } dB
song-levelled-off = desligado
song-levelled-none = nenhum

song-fixes = correções
song-fixes-none = nenhuma
song-fix-bank = banco { $count }
song-fix-mute = mudo { $count }

song-lyrics = letra
song-flavor-soft-karaoke = soft-karaoke
song-flavor-lyric-events = eventos de letra
song-flavor-named-text-track = trilha de texto
song-flavor-none = sem letra

song-damage = danos
song-damage-cut = cortadas { $count }
song-damage-gone = perdidas { $count }
song-damage-notes = notas { $count }

## O painel de conexão

connect-heading = Controle remoto
connect-local-only = O controle remoto só funciona nesta máquina
connect-local-only-detail = Aguardando conexões em { $address }. Para um celular conectar, mude o endereço para 0.0.0.0.
connect-no-network = Sem rede
connect-no-network-detail = Conecte esta máquina ao Wi-Fi ou a um cabo de rede para usar o controle remoto.
connect-unavailable = Controle remoto indisponível
connect-no-address = Nenhum endereço utilizável foi encontrado.
connect-factory-pin = · PIN { $pin }
connect-other-addresses = { $count ->
    [0] mais { $count } endereços
    [one] mais { $count } endereço
   *[other] mais { $count } endereços
 }
connect-browser-key = Ctrl+I abre o controle remoto no navegador

## O número que alguém está digitando

number-invalid = número inválido

## O painel de músicas

songs-search-placeholder = Buscar músicas, artistas ou números...
songs-filter-all = Todos
songs-filter-everything = Tudo
songs-filter-title = Música
songs-filter-artist = Artista
songs-filter-code = Código
songs-filter-languages = Idioma
songs-filter-initial = A–Z
songs-col-code = #
songs-col-title = Música
songs-col-artist = Artista
songs-action-queue = Fila
songs-empty = Nenhuma música encontrada
songs-loading = Buscando...

## O painel da fila

queue-panel-requests-heading = Pedidos
queue-panel-accept = Aceitar
queue-panel-decline = Recusar
queue-panel-songs-tab = Músicas

## A machine on a song library

library-stopped-answering = A biblioteca de músicas não está respondendo
library-fetching = Buscando a música { $number } na biblioteca de músicas

## The question about the recommended sound bank

bank-question-heading = Instrumentos com som melhor
bank-question = Baixar o banco de sons { $bank } ({ $size } MB)? Ele soa melhor que o que vem com o app.
bank-question-license = Licença: { $license }
bank-question-download = Baixar
bank-question-not-now = Agora não
bank-question-later = Baixe depois: Configurar a máquina, depois Som

## The sample songs

sample-songs-add = Adicionar músicas de exemplo
