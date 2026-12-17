# As páginas do KaraokeMachine Package Builder, em português do Brasil.
#
# **Linguagem simples de aplicativo**, a regra com que todo catálogo do projeto começa. Quem lê aqui
# é quem organiza um acervo de centenas de milhares de arquivos em um computador, então o registro é
# o de quem opera: uma ou duas frases, a consequência primeiro, e uma palavra para o controle em vez
# de uma explicação dele.
#
# **Esta é uma tradução, e o português é quem a governa.** Não é o inglês palavra por palavra: a
# frase é escrita como se escreve em português. Veja `Translations are governed by their own
# language`.
#
# **`locale` é a língua desta interface e `language` é a de uma música.** As duas aparecem na mesma
# página aqui, então uma chave diz `settings-locale-` para a primeira e `songs-language-` para a
# segunda, e nenhuma das duas atravessa.
#
# **Os dados ficam como chegam.** O título de uma música, o artista, o caminho de uma pasta, uma
# etiqueta que alguém digitou e os nomes que `km_kmpkg::Language` carrega para os seletores de língua
# são valores, e traduzi-los não é tarefa deste arquivo.

## O cabeçalho ---------------------------------------------------------------

nav-songs = Músicas
nav-lyrics = Letras
nav-folders = Pastas
nav-favorites = Favoritas
nav-duplicates = Repetidas
nav-packages = Pacotes
nav-scan = Leitura
nav-settings = Ajustes

nav-lyrics-title = procurar uma música por um trecho da letra
nav-root-title = abrir outra pasta

header-songs = { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
  }
header-files = { $count ->
    [0] { $count } arquivos
    [one] { $count } arquivo
   *[other] { $count } arquivos
  }
header-failed = { $count ->
    [0] { $count } com falha
    [one] { $count } com falha
   *[other] { $count } com falha
  }
header-favorites = { $count ->
    [0] { $count } favoritas
    [one] { $count } favorita
   *[other] { $count } favoritas
  }

header-machine-title = { $address } (altere em Ajustes)
header-machine-none = nenhuma máquina definida
header-machine-none-title = Escolha uma máquina em Ajustes para usar Tocar e Instalar
header-library-no-play = Uma biblioteca de músicas não tem tela, então não pode tocar músicas.
play-library-refused = Uma biblioteca de músicas não tem tela, então não pode tocar músicas. Escolha uma máquina em Ajustes para tocar uma música.
header-version-title = a versão deste programa

header-open-browser = Abrir no navegador
header-open-browser-title = abrir esta página no seu navegador padrão
header-quit = Sair
header-quit-title = fechar este programa

## Palavras que um controle diz em mais de uma página --------------------------

action-save = Salvar
action-cancel = Cancelar
action-ok = OK

## Agir sobre um filtro inteiro ------------------------------------------------
#
# As cinco confirmações dizem as mesmas três coisas: quantas, quais músicas e o que aconteceria com
# elas. A contagem e o botão são compostos no Rust, e cada língua escolhe a própria forma do plural.

confirm-songs = { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
  }
confirm-files = { $count ->
    [0] { $count } arquivos
    [one] { $count } arquivo
   *[other] { $count } arquivos
  }
confirm-whole-corpus = o acervo inteiro, porque nenhum filtro está aplicado
confirm-whole-corpus-unnarrowed = o acervo inteiro, porque nenhum filtro está aplicado
confirm-matching = que correspondem a
confirm-with = com
confirm-without = sem
confirm-into = para
confirm-out-of = fora de
confirm-read-again = ler de novo
confirm-deleting = excluídas
confirm-undeleting = restauradas
confirm-delete-packaged = { $count ->
    [0] { $count } delas estão em um pacote
    [one] { $count } delas está em um pacote
   *[other] { $count } delas estão em um pacote
  }

confirm-set = Sim, definir { $count }
confirm-tag = Sim, etiquetar { $count }
confirm-untag = Sim, remover a etiqueta de { $count }
confirm-file = Sim, adicionar { $count }
confirm-unfile = Sim, remover { $count }
confirm-reread = Sim, reler { $count }
confirm-delete = Sim, excluir { $count }
confirm-undelete = Sim, restaurar { $count }
package-add-room-left = que tem espaço para { $room }, então só as { $room } primeiras desta ordem são adicionadas

## Filtros que alguém nomeou ----------------------------------------------------

saved-band = salvos
saved-none = Nenhum filtro salvo ainda. Filtre a lista e dê um nome ao filtro para salvá-lo.
saved-name-placeholder = dê um nome a este filtro
saved-keep-page = incluir o número da página
saved-whole-corpus = o acervo inteiro
saved-update-title = substituir { $name } pelo filtro atual
saved-rename-title = renomear este filtro
saved-forget-title = excluir este filtro
saved-update-confirm = Substituir o filtro salvo “{ $name }” pelo filtro atual? As configurações atuais dele, inclusive a página, serão perdidas.
saved-forget-confirm = Excluir o filtro salvo “{ $name }”? Nenhuma música é alterada.
saved-already-saved = já está salvo, como
saved-replace-it = Sim, substituir

## As páginas da lista -----------------------------------------------------------

songs-range = página { $page } de { $pages } ({ $total ->
    [0] { $total } músicas
    [one] { $total } música
   *[other] { $total } músicas
  })
songs-range-scanning = página { $page } de cerca de { $pages } (cerca de { $total ->
    [0] { $total } músicas
    [one] { $total } música
   *[other] { $total } músicas
  })
pager-scanning = lendo
pager-scanning-title = Uma leitura ainda está adicionando músicas, então o total pode mudar.
pager-first-title = a primeira página
pager-last-title = a última página

## A letra de uma música ---------------------------------------------------------

lyrics-decoded-as = lida como
lyrics-pin-encoding = Fixar esta codificação
lyrics-none = Este arquivo não tem letra.

## Abrir uma pasta ----------------------------------------------------------------

open-top-title = o topo
open-this-computer = este computador
open-place-home = Pasta pessoal
open-place-icloud = iCloud Drive
open-this-folder = Abrir esta pasta
open-create-database = Criar um banco de dados aqui
open-folders-named = pastas chamadas
open-part-of-a-name = parte de um nome

## As etiquetas da barra de filtros --------------------------------------------

chips-showing = mostrando
chips-remove-title = remover este filtro
chips-clear-all = limpar tudo

## As etiquetas de uma música ---------------------------------------------------

song-tags-none = Nenhuma.
song-tag-remove-title = remover esta etiqueta

## Os eventos de texto de uma música --------------------------------------------
#
# A aba com o que o arquivo guarda. As três primeiras colunas usam as abreviações que as telas de um
# sequenciador usam.

raw-none = Nenhum evento de texto.
raw-track = Trilha
raw-tick = Tick
raw-kind = Tipo
raw-text = Texto

## Páginas ----------------------------------------------------------------------

pager-previous = anteriores
pager-next = próximas
hits-range = página { $page } de { $pages } ({ $total ->
    [0] { $total } músicas
    [one] { $total } música
   *[other] { $total } músicas
  }), as mais parecidas primeiro

## Os dois botões de um pacote --------------------------------------------------

install-button = Instalar na máquina atual
install-build-first = Monte o pacote primeiro.
install-sends = Envia o pacote montado para a máquina de karaokê.
renumber-button = Renumerar tudo a partir de { $start }
renumber-note = Mantém a ordem atual. Qualquer número que você tenha definido à mão é substituído.
package-advanced = Avançado

## Procurar uma máquina na rede -------------------------------------------------

discovered-none-lead = Nenhuma máquina foi encontrada nesta rede. Uma máquina só pode ser encontrada quando o ajuste
discovered-none-tail = dela está ligado.
discovered-select = Usar
discovered-already-set = já selecionada
discovered-library = biblioteca de músicas

## Ajustes: a língua deste programa -------------------------------------------

settings-locale-heading = A língua deste programa
settings-locale-field = Mostrar estas páginas em
settings-locale-note = A língua das páginas do próprio programa. Não muda nada nas músicas. A língua de uma música é aquela em que ela é cantada, e você define isso na música ou no pacote.
settings-locale-save = Salvar

## O que o navegador diz por conta própria ------------------------------------

js-answered = { $what } respondeu { $status }
js-unreachable = Não foi possível conectar ao Package Builder. Ele pode ter sido fechado.
js-timed-out = { $what } demorou demais para responder.
js-swap-failed = Não foi possível mostrar a resposta de { $what }.
js-the-tool = o programa

## Arquivos que não foram lidos --------------------------------------------------

failures-heading = Arquivos que não foram lidos
failures-count = Quantos
failures-reason = Motivo
failures-example = Exemplo
failures-remove = Remover
failures-restore = Restaurar
failures-remove-title = { $count ->
    [0] Oculta os { $count } arquivos que falham agora por este motivo. Arquivos que passarem a falhar por este motivo depois voltam para a lista.
    [one] Oculta o { $count } arquivo que falha agora por este motivo. Um arquivo que passar a falhar por este motivo depois volta para a lista.
   *[other] Oculta os { $count } arquivos que falham agora por este motivo. Arquivos que passarem a falhar por este motivo depois voltam para a lista.
  }
failures-reasons-removed = { $count ->
    [0] { $count } motivos removidos
    [one] { $count } motivo removido
   *[other] { $count } motivos removidos
  }
failures-still-here = Estes arquivos continuam na pasta e continuam sem poder ser lidos. Remover um motivo só o oculta da lista acima.

failure-parsed = lido
failure-unreadable = não foi possível ler
failure-not-midi = não é um arquivo MIDI legível
failure-not-video = não é um arquivo de vídeo legível
failure-video-unsupported = é um vídeo, e esta versão foi compilada sem suporte a vídeo
failure-missing-graphics = é um MP3 sem arquivo .cdg ao lado, então não tem letra
failure-orphan-graphics = é um arquivo .cdg sem arquivo de áudio ao lado
failure-not-audio = não é um arquivo de áudio legível
failure-bad-graphics = é um arquivo .cdg que não mostra letra nenhuma
failure-bad-ultrastar = é um arquivo UltraStar que não pode ser tocado
failure-ultrastar-audio = é um arquivo UltraStar cujo MP3 não está na mesma pasta
failure-bad-lrc = é um arquivo LRC sem letra sincronizada
failure-lrc-audio = é um arquivo LRC sem um MP3 correspondente na mesma pasta
failure-bad-zip = é um arquivo zip que não pode ser lido como uma única música
failure-panicked = o leitor de arquivos travou neste arquivo

## A lista de etapas de um trabalho demorado ----------------------------------------

steps = Etapas
step-not-needed = não foi preciso desta vez
step-not-reached = não executada

## Ler o acervo --------------------------------------------------------------------

scan-reads-lead = Lê e analisa todo arquivo compatível em
scan-unchanged-skipped = Arquivos que não mudaram são pulados, a menos que esta versão do programa os analise de outro jeito.
scan-reanalyze = Reanalisar tudo
scan-reanalyze-note = lê todos os arquivos de novo e depois procura gravações repetidas de novo.
scan-changed = Ler o que mudou
scan-last-run = última vez
scan-never-run = esta pasta nunca foi lida
scan-stale-analysis = { $count ->
    [0] { $count } músicas foram analisadas por uma versão anterior deste programa. Leia a pasta para atualizá-las. Não é preciso fazer mais nada.
    [one] { $count } música foi analisada por uma versão anterior deste programa. Leia a pasta para atualizá-la. Não é preciso fazer mais nada.
   *[other] { $count } músicas foram analisadas por uma versão anterior deste programa. Leia a pasta para atualizá-las. Não é preciso fazer mais nada.
  }
scan-browse-what-was-found = Ver o que foi encontrado
scan-stopped-early = A leitura parou antes de terminar. Tudo o que foi lido até aqui está salvo, mas a pasta não está marcada como lida. Leia de novo para continuar. Os arquivos que não mudaram são pulados, então a leitura continua de onde parou.
scan-stopped-in-tail = A leitura parou depois de ler e salvar todos os arquivos, então a pasta está marcada como lida. A lista de pastas é refeita na próxima vez que você abrir a página Pastas, o que pode levar alguns minutos numa pasta grande.

scan-tally = { $done } de { $total } lidos · { $percent }% no banco de dados ({ $written } gravados nesta vez) · { $parsed } analisados · { $skipped } sem mudança
scan-failed = { $count ->
    [0] { $count } com falha
    [one] { $count } com falha
   *[other] { $count } com falha
  }
scan-waiting = { $count ->
    [0] { $count } esperando para serem gravados
    [one] { $count } esperando para ser gravado
   *[other] { $count } esperando para serem gravados
  }
scan-waiting-title = Lidos e analisados, mas ainda não salvos no banco de dados. Músicas novas continuam aparecendo na lista até isto chegar a zero.

scan-found = { $count ->
    [0] { $count } arquivos encontrados até agora
    [one] { $count } arquivo encontrado até agora
   *[other] { $count } arquivos encontrados até agora
  }
scan-rate = { $rate } arquivos por segundo
scan-remaining = faltam uns { $time }
scan-step-if-changed = só se algo mudou
scan-stop = Parar
scan-stop-title = Para depois de salvar os arquivos já lidos. Tudo o que foi lido fica salvo, e a próxima leitura continua de onde parou.
scan-stopping = Parando: salvando os arquivos já lidos.

scan-meter-reading = lendo
scan-phase-preparing = carregando os resultados da última leitura
scan-phase-looking = procurando arquivos
scan-phase-reading = lendo e analisando
scan-phase-indexing = indexando as pastas
scan-phase-forgetting = removendo arquivos que não existem mais
scan-phase-duplicates = procurando repetidas
scan-phase-measuring = otimizando o banco de dados
scan-phase-stopped = parado
scan-phase-finished = terminado

## As colunas da lista ---------------------------------------------------------------

songs-no-matches = Nada corresponde.
songs-select-all-title = selecionar todas desta página. Com shift, clique em duas caixas para selecionar as linhas entre elas
column-artist = Artista
column-title = Título
column-first-words = Início da letra
column-language = Língua
column-length = Dur.
column-suitability = Adequação
column-score = Nota
column-score-title = A sua nota
column-melody = Melodia
column-melody-title = Marcado quando um canal de melodia foi encontrado. Passe o mouse para ver qual canal
column-copies = Cópias
column-copies-title = Cópias idênticas byte a byte no disco
column-versions = Versões
column-versions-title = Outros arquivos que parecem ser a mesma gravação

## Andar pelas pastas deste computador ------------------------------------------------

open-indexed = indexada
open-open = Abrir
open-nothing-found = nada encontrado
open-no-folder-called-that = nenhuma pasta com esse nome aqui
folders-range = página { $page } de { $pages } ({ $total ->
    [0] { $total } pastas
    [one] { $total } pasta
   *[other] { $total } pastas
  })

## Favoritas -----------------------------------------------------------------------

favorites-new-placeholder = nova lista
favorites-create = Criar
favorites-none-yet = Nenhuma ainda.
favorites-name = Nome
favorites-songs = Músicas
favorites-second-copies = Cópias extras
favorites-second-copies-title = Entradas que são outra versão de uma música que já está nesta lista
favorites-working-list = Lista de trabalho
favorites-working-list-title = Uma lista temporária de músicas para organizar depois, e não uma favorita comum
favorites-set-aside-title = as músicas desta lista estão separadas para organizar depois
favorites-rename = Renomear
favorites-tidy = Remover cópias extras
favorites-delete = Excluir
favorites-tidy-confirm = { $count ->
    [0] Remover { $count } entradas de { $name }? Cada uma é outra cópia de uma música que já está nesta lista. A melhor cópia de cada música continua.
    [one] Remover { $count } entrada de { $name }? Ela é outra cópia de uma música que já está nesta lista. A melhor cópia de cada música continua.
   *[other] Remover { $count } entradas de { $name }? Cada uma é outra cópia de uma música que já está nesta lista. A melhor cópia de cada música continua.
  }
favorites-delete-confirm = Excluir { $name }? As músicas dela não são excluídas.
favorites-delete-confirm-sourcing = { $count ->
    [0] Estes pacotes recebem as músicas desta lista, e a próxima sincronização deles removeria todas as músicas que ela adicionou: { $packages }.
    [one] { $packages } recebe as músicas desta lista. A próxima sincronização dele removeria todas as músicas que esta lista adicionou.
   *[other] Estes pacotes recebem as músicas desta lista, e a próxima sincronização deles removeria todas as músicas que ela adicionou: { $packages }.
  }

## Procurar pela letra ---------------------------------------------------------------

lyrics-contain = a letra tem
lyrics-part-of-a-lyric = um trecho da letra
lyrics-how-it-matches = Os acentos são ignorados. A última palavra pode estar incompleta. Ponha palavras entre aspas para encontrá-las nessa ordem.

## As duas abas de curadoria ---------------------------------------------------------

curate-package = Pacote
curate-add = Adicionar
curate-no-packages = Nenhum pacote ainda.
curate-put-ticked-in = adicionar as selecionadas a
curate-file = Adicionar
curate-no-favorites = Nenhuma lista ainda.

## Montar um pacote ---------------------------------------------------------------

build-phase-starting = começando
build-phase-reading = lendo o pacote
build-phase-packaging = { $count ->
    [0] empacotando { $count } músicas
    [one] empacotando { $count } música
   *[other] empacotando { $count } músicas
  }
build-phase-song = música { $index } de { $total }: { $name }
build-phase-encoding = recodificando a música { $number } (isso pode demorar)
build-phase-writing = gravando { $name } (todas as músicas lidas)
build-phase-done = pronto
build-phase-stopped = parado

build-done = { $done } de { $total } ({ $percent }%)
build-volume-now = Volume { $number }
build-written = { $count } adicionadas
build-skipped = { $count } puladas
build-encoding = recodificando esta música, { $percent }%. A contagem de músicas não muda até isso terminar.

## Procurar pela letra, continuação --------------------------------------------------

lyrics-type-a-line = Digite um trecho da letra para encontrar as músicas que o contêm.
lyrics-none-indexed-lead = Nenhuma letra foi indexada ainda. Use “Reanalisar tudo” na página
lyrics-none-indexed-tail = .
lyrics-not-found = Nada encontrado.

## Músicas com nome parecido ---------------------------------------------------------

similar-heading = Músicas com nome parecido
similar-how-it-matches = Maiúsculas, acentos, pontuação e palavras como “the” ou “karaoke” são ignorados. Palavras com erro de digitação também são encontradas. Os nomes mais parecidos vêm primeiro, e os últimos podem ser de outras músicas.
similar-type-a-name = Digite um título ou um artista para encontrar músicas com nome parecido.
similar-not-found = Nenhuma música tem nome parecido.
similar-likeness-title = o quanto os dois nomes se parecem
similar-searched-from-title = a música de onde esta busca partiu

## Músicas que cantam as mesmas palavras ------------------------------------------------

words-heading = Músicas com a mesma letra
words-how-it-matches = Créditos, endereços da web e rótulos de seção são pulados, e maiúsculas, acentos e pontuação são ignorados. Um arquivo sem uma estrofe, ou com um verso transcrito de outro jeito, ainda é encontrado. Regravações com a letra modificada e pot-pourris não são.
words-too-few = Esta música tem letra de menos para comparar com outras músicas.
words-not-found = Nenhuma outra música tem esta letra.
words-likeness-title = o quanto das duas letras é igual palavra por palavra
column-likeness = Semelhança
column-language-title = A língua em que é cantada, como código ISO 639-1
column-suitability-title = Adequação automática, de 0 a 10
column-score-own-title = A sua nota, de 0 a 10 ou em branco

## A árvore de pastas -----------------------------------------------------------------

folders-all = todas as pastas
folders-none-lead = Nenhuma pasta para mostrar. Ou esta pasta não tem músicas legíveis, ou o acervo ainda não foi
folders-none-link = lido
folders-none-tail = .
folders-folder = Pasta
folders-songs-title = Número de músicas diferentes nesta pasta e nas subpastas (não de arquivos)
folders-suitability-title = Adequação automática média dessas músicas, de 0 a 10
folders-up = subir
folders-files-here = arquivos aqui
folders-browse = Abrir
folders-only-this = Só esta pasta

## Uma linha da lista ---------------------------------------------------------------

row-artist-title = todas as músicas de { $artist }
row-melody-title = canal { $channel }
row-versions-title = { $count ->
    [0] esta linha representa { $count } arquivos que parecem ser a mesma gravação
    [one] esta linha representa { $count } arquivo que parece ser a mesma gravação
   *[other] esta linha representa { $count } arquivos que parecem ser a mesma gravação
  }
row-hidden-version-count-title = { $count ->
    [0] um de { $count } arquivos que parecem ser a mesma gravação
    [one] um de { $count } arquivo que parece ser a mesma gravação
   *[other] um de { $count } arquivos que parecem ser a mesma gravação
  }
row-hidden-version = oculta
row-hidden-version-title = a lista de músicas mostra outra versão desta gravação no lugar desta. Clique para abrir aquela
row-favorites-close = fechar a lista
row-favorites-filed = { $count ->
    [0] está em { $count } listas. Escolha outra, ou remova de uma
    [one] está em { $count } lista. Escolha outra, ou remova de uma
   *[other] está em { $count } listas. Escolha outra, ou remova de uma
  }
row-favorites-working = { $count ->
    [0] está em { $count } listas de trabalho e em nenhuma favorita comum. Escolha uma lista, ou remova de uma
    [one] está em { $count } lista de trabalho e em nenhuma favorita comum. Escolha uma lista, ou remova de uma
   *[other] está em { $count } listas de trabalho e em nenhuma favorita comum. Escolha uma lista, ou remova de uma
  }
row-favorites-none = adicionar a uma lista
row-take-out-of = remover de { $name }
row-put-in = adicionar a { $name }

row-from-file-name = nome do arquivo
row-no-title-title = nenhum título foi encontrado dentro do arquivo
row-edited = ed
row-edited-title = editado
row-deleted = excluída
row-deleted-title = esta música foi excluída. Ela não aparece em nenhuma lista, busca ou pacote
row-file-name-title = nome do arquivo
row-language-unknown = sem língua
row-language-more = mais
row-set = Definir
row-score-title = a sua nota
row-edit-title = editar o título e o artista aqui
row-youtube-title = procurar no YouTube
row-similar-title = procurar músicas com nome parecido
row-words-title = procurar músicas com a mesma letra
row-which-favorite = em qual lista?
row-working-lists = listas de trabalho
row-no-favorites = Nenhuma lista ainda. Digite um nome para criar uma e adicionar esta música a ela.
row-create-and-file = Criar e adicionar

## Abrir uma pasta, enquanto demora ---------------------------------------------------

opening-database = abrindo o banco de dados
opening-closing-previous = fechando a pasta que estava aberta
opening-up-to-date = atualizando o banco de dados
opening-indexing = { $missing ->
    [0] criando { $missing } índices que faltam e reunindo estatísticas
    [one] criando { $missing } índice que falta e reunindo estatísticas
   *[other] criando { $missing } índices que faltam e reunindo estatísticas
  }
opening-working-out-language = detectando a língua de cada música
opening-tidying-text = limpando o texto lido dos arquivos
opening-folding = preparando { $done } de { $total } títulos para a ordenação
opening-reading-words = lendo a letra de { $done } de { $total } músicas
opening-gathering-statistics = reunindo estatísticas do acervo inteiro
opening-folding-journal = salvando as alterações pendentes no banco de dados
opening-finishing = terminando

# Os mesmos onze, como os nomes na lista de etapas ao lado da frase acima. Sem as contagens, que
# aparecem junto da etapa em andamento como `opening-step-count`.
opening-step-closing-previous = fechando a pasta que estava aberta
opening-step-database = abrindo o banco de dados
opening-step-up-to-date = atualizando o banco de dados
opening-step-indexing = criando os índices
opening-step-folding = preparando os títulos para a ordenação
opening-step-working-out-language = detectando a língua de cada música
opening-step-reading-words = lendo a letra de cada música
opening-step-tidying-text = limpando o texto lido dos arquivos
opening-step-gathering-statistics = reunindo estatísticas do acervo inteiro
opening-step-folding-journal = salvando as alterações pendentes no banco de dados
opening-step-finishing = terminando
opening-step-count = { $done } de { $total } · { $percent }%

## O seletor de pastas --------------------------------------------------------------

open-title = Abrir uma pasta
open-back = voltar
open-opening-a-folder = abrindo uma pasta
open-choose-a-folder = escolha uma pasta de arquivos de karaokê
open-opening = Abrindo
open-opened = Aberta
open-progress = Abrindo { $root }: { $phase } · { $seconds }s.
open-migrating-hint = Na primeira vez que uma nova versão abre um acervo grande, ela atualiza o banco de dados, o que pode levar alguns minutos. Se você parar, isso continua na próxima vez.
open-recent = Recentes
open-database-gone = o banco de dados não existe mais
open-not-found = não encontrada
open-forget-title = remover desta lista
open-browse = Procurar
open-browse-this-computer = Procurar neste computador
open-or-type-a-path = Ou digite um caminho
open-path-placeholder = uma pasta de arquivos .mid, .kar, .mp3+.cdg ou de vídeo
open-create-here = Criar aqui
open-recent-counts = { $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
  } · { $files ->
    [0] { $files } arquivos
    [one] { $files } arquivo
   *[other] { $files } arquivos
  }

## Entrar numa máquina ---------------------------------------------------------------

access-signed-in = Conectado a esta máquina.
access-forget-it = Esquecer a senha
access-debugging-off = Desligar a depuração
access-debugging-on = Ligar a depuração
access-what-signing-in-buys = Entrar dá a você acesso de administrador, necessário para enviar e instalar pacotes. A depuração é um ajuste separado, na própria máquina. O botão Tocar precisa dela para testar uma música numa máquina que não seja este computador. A mudança vale quando aquela máquina reiniciar, então o botão acima mostra o ajuste que ela está usando agora.
access-password-saved = A senha desta máquina está salva neste computador.
access-retype = Digitar outra senha
access-password = Senha
access-password-placeholder = senha de administrador
access-remember-it = lembrar a senha neste computador
access-sign-in = Entrar
access-which-password-lead = A senha de administrador da máquina, a mesma que a página
access-which-password-tail = dela pede. Se nenhuma senha foi definida, use o PIN de seis dígitos que aparece na tela da máquina. A senha é trocada por um token de acesso, que fica na memória até você fechar este programa.
access-tick-to-save = Marque a caixa para salvar a senha na pasta de configurações deste computador, sob o ID desta máquina. Ela nunca é salva na pasta das músicas.
access-owner-only = Só você pode ler o arquivo.
access-no-protection = O arquivo não tem proteção além da sua pasta de perfil.
access-nothing-to-save-for = Nenhuma máquina respondeu neste endereço ainda, então não há senha para salvar. Clique em “Salvar e verificar” primeiro.

## Arquivos que parecem uma mesma gravação ----------------------------------------------

duplicates-heading = Arquivos que parecem ser a mesma gravação
duplicates-none-lead = Nenhuma repetida encontrada ainda. Isto compara a estrutura de cada música com a de todas as outras, então a pasta precisa ser lida antes. Para algumas centenas de milhares de arquivos leva alguns segundos.
duplicates-none-tail = faz isto automaticamente no final, então você só precisa usar este botão entre uma leitura e outra.
duplicates-found = { $groups ->
    [0] { $groups } grupos de arquivos parecem ser a mesma gravação. A lista mostra só a melhor cópia de cada grupo e oculta as outras { $hidden } músicas, para você não organizá-las duas vezes.
    [one] { $groups } grupo de arquivos parece ser a mesma gravação. A lista mostra só a melhor cópia de cada grupo e oculta as outras { $hidden } músicas, para você não organizá-las duas vezes.
   *[other] { $groups } grupos de arquivos parecem ser a mesma gravação. A lista mostra só a melhor cópia de cada grupo e oculta as outras { $hidden } músicas, para você não organizá-las duas vezes.
  }
duplicates-nothing-to-judge = Nada foi juntado, e você não precisa revisar nada. Só ouvindo dá para saber se os arquivos de um grupo são mesmo a mesma gravação, então a página de cada música lista o grupo dela, com um botão de tocar ao lado de cada versão. Para desligar o agrupamento, use “todas as versões” na barra de filtros da lista.
duplicates-look-again = Procurar de novo
duplicates-look-again-note = Lê o acervo inteiro e substitui os resultados anteriores. Um par que não corresponde mais é removido. Um par que você marcou como diferente continua assim.
duplicates-identical-heading = Cópias idênticas byte a byte
duplicates-identical-note = Não há nada a fazer aqui. As músicas são identificadas por um hash do conteúdo, então arquivos idênticos já são uma música com vários caminhos. A coluna Cópias mostra quantos.
duplicates-more-than-one-copy = Músicas com mais de uma cópia, as com mais cópias primeiro

## Pacotes --------------------------------------------------------------------------

packages-new = Novo pacote
packages-name = Nome
packages-name-placeholder = Rock Clássico Vol 1
packages-volumes = { $count ->
    [0] { $count } volumes
    [one] { $count } volume
   *[other] { $count } volumes
  }
packages-version = Versão
packages-version-title = Três números separados por pontos, como 1.0.0
packages-publisher = Quem publica
packages-first-number = Primeiro número
packages-numbering = O ID do pacote é gerado e nunca muda, então montar de novo com mais músicas atualiza o mesmo pacote. Os números das músicas de um pacote vão de 1 a { $highest }. A máquina acrescenta os milhares que identificam o pacote, então os números que você digita aqui não podem coincidir com os de outro pacote instalado.
packages-create = Criar
packages-open = Abrir pacote
packages-path-to = Caminho de um
packages-import-note = As músicas são associadas a este acervo pelo hash do conteúdo, e as correções salvas no pacote também são importadas. Músicas cujos arquivos não estão na pasta do acervo são listadas, e não puladas sem aviso.
packages-import = Importar
packages-from = A partir de
packages-last-built = Montado em
packages-never = nunca
packages-delete-confirm = Excluir o pacote { $name }? As músicas e os arquivos .kmpkg já montados não são excluídos.

## Um pacote ------------------------------------------------------------------------

package-id-title = O ID gerado deste pacote. Ele nunca muda.
package-id = ID
package-volume-format = nome do volume
package-volume-format-title = Como o número do volume é acrescentado depois do nome do pacote, no nome do arquivo e no manifesto. Ele é acrescentado quando o pacote tem dois volumes, ou desde o primeiro volume quando a caixa abaixo está marcada.
package-volume-format-note = {"{"}n{"}"} é o número: vol{"{"}n{"}"} gera vol1, vol2.
package-number-one-volume = numerar o volume mesmo quando há só um
package-number-one-volume-title = Para um pacote que vai passar de 999 músicas. O primeiro arquivo se chama vol1 desde a primeira montagem, então o nome dele não muda quando um segundo volume é criado.
package-find-songs = Procurar músicas para adicionar
package-folder = pasta
package-file = arquivo do pacote
package-build = Montar o arquivo do pacote
package-build-all = Montar todos os volumes
package-build-all-note = Cada volume é gravado na pasta com o próprio nome padrão.
package-write-listing = salvar também uma lista das músicas ao lado
package-build-linked = montar um pacote vinculado, que não contém arquivos de música
package-build-linked-hint = Um pacote vinculado indica cada arquivo de música pelo caminho dele nesta pasta. Ele só toca em uma máquina que permite pacotes vinculados e tem uma pasta com estes mesmos arquivos. Músicas dentro de um arquivo zip são puladas, e os vídeos não são recodificados.
packages-linked = vinculado
package-build-linked-root = Um pacote vinculado toca as músicas da pasta { $folder }. A máquina precisa ter essa pasta dentro da pasta de pacotes vinculados dela.
package-build-linked-root-all = As músicas não estão numa pasta em comum, então um pacote vinculado as toca de qualquer lugar da pasta de pacotes vinculados da máquina.
package-spec-file = arquivo da especificação
package-write-spec = Gravar especificação
package-spec-for = Especificação para
package-name = nome
package-version = versão
package-volume = volume
package-publisher = quem publica
package-first-number = primeiro número
package-default-language-title = Usada para qualquer música deste pacote que não tenha língua definida. Só muda o pacote, não as músicas.
package-unclassified-are = Língua padrão
package-refuse-to-build = nenhuma (interromper a montagem)
package-in-this-corpus = neste acervo
package-every-language = todas as línguas
package-empty = Vazio.
package-member-count = { $count } de { $highest } músicas. Um pacote que recebe as músicas das favoritas abre um novo volume quando as listas passam disso.
package-volume-tab = { $count ->
    [0] Volume { $number } · { $count } músicas
    [one] Volume { $number } · { $count } música
   *[other] Volume { $number } · { $count } músicas
  }
package-number = Nº
package-source-missing = arquivo de origem não encontrado
package-numbering-note = Um número é salvo quando você sai do campo. Um número já usado por outra música deste pacote não é aceito, e os números não são trocados automaticamente. Quando uma sincronização remove uma música, o número dela fica reservado para ela. Nenhuma outra música recebe esse número até você preenchê-lo ou liberá-lo.
package-held-for = Reservado para
package-held-title = Uma sincronização removeu esta música, mas um livro de músicas impresso ainda a mostra neste número. Coloque aqui outra versão dela, ou libere o número.
package-held-gone = não está mais no acervo
package-held-move = Mover o nº { $number } para cá
package-held-move-volume = Mover o nº { $number } do volume { $volume } para cá
package-held-from-volume = Do volume
package-held-from-number = Nº
package-held-fill = Mover para cá
package-held-move-open = Mover uma música para cá…
package-held-release = Liberar

## Um pacote que vem das favoritas ---------------------------------------------

package-sourced-from = Recebe músicas de
package-no-sources-yet = Nenhuma lista ainda, então você mesmo adiciona as músicas a este pacote.
package-no-favorites-lead = Nenhuma favorita ainda. Crie uma na página
package-every-list-is-a-source = Este pacote já recebe músicas de todas as listas disponíveis.
package-also-source-from = Receber músicas também de
package-add-source = Adicionar
package-sources-note = Um pacote que recebe as músicas de uma lista contém o que essa lista contém. Ele não aparece quando você adiciona músicas a um pacote uma a uma. Listas de trabalho não podem ser usadas, porque guardam músicas separadas para organizar depois.
sync-button = { $count ->
    [0] Sincronizar com { $count } listas…
    [one] Sincronizar com { $count } lista…
   *[other] Sincronizar com { $count } listas…
  }
sync-note = Adiciona as músicas das listas e remove as que não estão mais nelas. As músicas que ficam mantêm os números, e o número de uma música removida fica reservado.
sync-no-sources-note = Adicione uma lista acima para preencher este pacote com ela.
sync-from = com
sync-adding = { $count ->
    [0] { $count } serão adicionadas
    [one] { $count } será adicionada
   *[other] { $count } serão adicionadas
  }
sync-removing = { $count ->
    [0] { $count } serão removidas, com os números reservados
    [one] { $count } será removida, com o número reservado
   *[other] { $count } serão removidas, com os números reservados
  }
sync-returning = { $count ->
    [0] { $count } vão recuperar os números reservados
    [one] { $count } vai recuperar o número reservado
   *[other] { $count } vão recuperar os números reservados
  }
sync-keeping = { $count ->
    [0] { $count } vão continuar como estão
    [one] { $count } vai continuar como está
   *[other] { $count } vão continuar como estão
  }
sync-starts-volumes = { $count ->
    [0] todos os volumes estão cheios, então isto abre { $count } novos
    [one] todos os volumes estão cheios, então isto abre um novo
   *[other] todos os volumes estão cheios, então isto abre { $count } novos
  }
from-filter-keep-sourced = e continuar preenchendo o pacote com

package-raise-first-build = aumentar a versão em toda montagem depois desta
package-raise-to = aumentar a versão para { $version } nesta montagem
package-raise-not-three-numbers = aumentar a versão (não é possível, porque “{ $version }” não são três números)

## Ajustes ----------------------------------------------------------------------------

settings-machine = Máquina
settings-base-url = endereço
settings-save-and-check = Salvar e verificar
settings-discover = Procurar
settings-discover-note = Lista as máquinas encontradas nesta rede. Nada muda até você clicar em “Usar”.
settings-machine-used-for = Usada para testar uma música e para instalar um pacote pronto.
settings-here-lead = Esta máquina roda neste computador, então o teste envia a ela o caminho do arquivo, sem copiar o arquivo. Ela só toca arquivos dentro das pastas listadas no ajuste
settings-here-tail = dela. Essa lista vem vazia numa instalação nova, então o teste falha até você adicionar uma pasta a ela.
settings-elsewhere-lead = Esta máquina está em outro computador da rede, então o teste envia a música, o que pode demorar no caso de um vídeo. Ela só aceita envios quando o ajuste
settings-elsewhere-tail = dela está ligado. Esse ajuste vem desligado numa máquina nova, então o teste falha até você ligá-lo.
settings-which-setting-lead = A mensagem de erro diz qual ajuste mudar. Rode
settings-on-that-machine = naquela máquina
settings-which-setting-tail = para achar o arquivo de ajustes.

settings-backup = Cópia de segurança
settings-backup-to = gravar a cópia em
settings-write-backup = Gravar a cópia
settings-hand-set = { $count ->
    [0] { $count } músicas têm alterações feitas por você.
    [one] { $count } música tem alterações feitas por você.
   *[other] { $count } músicas têm alterações feitas por você.
  }
settings-restore-from = restaurar de
settings-overwrite = substituir
settings-restore = Restaurar
settings-restore-confirm = Restaurar a partir deste arquivo?

settings-suggested-tags = Etiquetas sugeridas
settings-comma-separated = separadas por vírgula
settings-kept-in = Guardadas em
settings-kept-in-tail = , que você também pode editar à mão.

settings-this-folder = Esta pasta
settings-root = Raiz
settings-files = Arquivos
settings-deleted = Excluídas
settings-did-not-parse = { $count ->
    [0] { $count } deles não puderam ser lidos
    [one] { $count } deles não pôde ser lido
   *[other] { $count } deles não puderam ser lidos
  }

## A barra de filtros da lista ----------------------------------------------------------

songs-find-placeholder = título ou artista
songs-find-title = parte de um título ou de um artista. Ponha palavras entre aspas para encontrá-las nessa ordem
songs-only-this-artist = só este artista
songs-artist-title = só as músicas exatamente deste artista
songs-sort = ordenar por
songs-sort-title = título
songs-sort-artist = artista
songs-sort-suitability = adequação
songs-sort-length = duração
songs-sort-updated = alteradas recentemente
songs-sort-added = adicionadas recentemente
songs-your-score = a sua nota
songs-your-score-title = a nota que você deu, na coluna Nota
songs-copies = cópias
songs-copies-title = quantos arquivos idênticos byte a byte esta música tem no disco
songs-language = língua
songs-language-not = excluir
songs-language-not-title = ocultar todas as músicas nesta língua, além das já excluídas do filtro
songs-show-filenames = mostrar os nomes dos arquivos
songs-show-filenames-title = mostrar o nome do arquivo de cada música ao lado do título
songs-show-first-words = mostrar o início da letra
songs-show-first-words-title = mostrar a primeira linha da letra de cada música, como aparece no livro de músicas impresso
songs-show-warnings = mostrar os avisos dos arquivos
songs-show-warnings-title = mostrar o que a análise encontrou de errado em cada música
songs-band-quality = Qualidade
songs-suitability-title = a qualidade do arquivo de origem
songs-any = qualquer
songs-unset = em branco
songs-set = preenchida
songs-melody-channel = canal de melodia
songs-melody-found = encontrado
songs-melody-not-found = não encontrado
songs-band-song = música
songs-media-type = tipo de mídia
songs-media-type-title = MIDI, vídeo, MP3+G, ou todos
songs-any-if-set = qualquer língua conhecida
songs-tags = etiquetas
songs-add-tag-title = incluir também as músicas com esta etiqueta
songs-add-one = adicionar uma
songs-suggested = sugerida
songs-lyrics = letra
songs-per-syllable = por sílaba
songs-per-line = por linha
songs-lyrics-none = nenhuma
songs-encoding = codificação
songs-encoding-title = “adivinhada” quer dizer que foi usado o CP1252 como alternativa. Isso é cerca de um terço de um acervo típico, e são as músicas cujo texto vale a pena conferir
songs-encoding-guessed = adivinhada
songs-encoding-detected = detectada
songs-encoding-pinned = fixada
songs-band-state = situação
songs-favorite = lista
songs-filed = nas favoritas
songs-filed-title = se a música está em alguma lista, em uma favorita comum (não uma lista de trabalho), ou em nenhuma
songs-in-any-favorite = em alguma lista
songs-in-filed-favorite = em uma favorita comum, não de trabalho
songs-in-no-favorite = em nenhuma lista
songs-in-no-filed-favorite = em nenhuma favorita comum
songs-more-than-one = mais de 1
songs-more-than-ten = mais de 10
songs-added = adicionada
songs-added-title = quando uma varredura encontrou esta música pela primeira vez
songs-added-day = no último dia
songs-added-week = nos últimos 7 dias
songs-added-month = nos últimos 30 dias
songs-added-over-month = há mais de 30 dias
songs-every-version = todas as versões
songs-every-version-title = mostrar todo arquivo de uma gravação, e não só a melhor cópia de cada
songs-not-packaged = fora de pacotes
songs-only-deleted = só as excluídas
songs-only-deleted-title = mostrar só as músicas excluídas

kind-midi = MIDI
kind-video = vídeo
kind-cdg = MP3+G
kind-ultrastar = UltraStar
kind-lrc = LRC

## As abas de curadoria -----------------------------------------------------------------

songs-tab-language = Língua
songs-tab-tags = Etiquetas
songs-tab-titles = Títulos
songs-tab-analysis = Análise
songs-tab-delete = Excluir
songs-scope-ticked = as músicas selecionadas
songs-scope-matching = todas as músicas da lista
songs-to = para
songs-set-language-of = definir a língua de
songs-only-if-not-set = só se ainda não tiver
songs-tag-add = adicionar
songs-tag-remove = remover
songs-delete = excluir
songs-undelete = restaurar
songs-delete-note = uma música excluída só aparece com o filtro "só as excluídas", e os arquivos dela não são lidos de novo
songs-the-tag = a etiqueta
songs-tag-title = Só letras ASCII, números e - são permitidos. Os acentos são removidos, então "Forró" vira "forro"
songs-apply = Aplicar
songs-make-package-called = criar um pacote com todas as músicas da lista, chamado
songs-make = Criar
songs-add = adicionar
songs-no-packages-lead = Nenhum pacote ainda. Crie um na página
songs-no-favorites-lead = Nenhuma lista ainda. Crie uma na página
songs-page-tail = .
songs-put-into = adicionar a
songs-take-out-of = remover de
songs-title-from-filename = Título a partir do nome do arquivo
songs-title-from-filename-note = Troca o título das músicas selecionadas pelo nome do arquivo delas, e limpa o artista definido no arquivo.
songs-fix-capitals = Corrigir maiúsculas
songs-fix-capitals-note = Põe maiúscula em cada palavra do título e do artista das músicas selecionadas, menos nas palavras curtas como "the" e "de". Nomes digitados por você que já misturam maiúsculas e minúsculas não são alterados.
songs-split-artist = Artista a partir do título
songs-split-artist-note = Divide o título das músicas selecionadas no primeiro "-" e passa a parte antes dele para o artista. Só as músicas sem artista são alteradas.
songs-recalculate-of = recalcular a adequação de
songs-recalculate = Recalcular
songs-recalculate-note = Lê cada arquivo de novo. As alterações feitas por você são mantidas.
songs-hint = Sugerir qual tocar primeiro
songs-hint-clear = Limpar
songs-hint-note = Numera as músicas MIDI selecionadas 1, 2, 3..., as melhores primeiro. A ordem da lista não muda e nada é salvo.

## A página de uma música ------------------------------------------------------------

song-back = voltar para a lista
song-no-title-title = o arquivo não tem título, então o nome do arquivo é mostrado
song-test-play = Ouvir
song-open-in-os = Abrir no sistema
song-similar = Nomes parecidos
song-words = Mesma letra
song-download = Baixar
song-youtube = YouTube
song-favorites-title = as listas em que esta música está

song-merged-lead = Esta música está marcada como a mesma gravação de
song-another-song = outra música
song-merged-tail = , então ela fica oculta na lista de músicas.
song-unmerge = Desfazer
song-duplicate-lead = Outro arquivo parece ser a mesma gravação e tem qualidade melhor, então a lista mostra
song-that-one = aquele
song-duplicate-tail = no lugar deste. Isso foi detectado automaticamente comparando os dois arquivos.
song-show-anyway = Mostrar mesmo assim
song-show-anyway-title = mostrar este arquivo na lista de novo, até a próxima busca por repetidas

song-tab-details = Detalhes
song-tab-files = Arquivos
song-tab-filing = Organizar
song-tab-lyrics = Letra
song-tab-advanced = Avançado

song-lyrics-heading = Letra na tela
song-lyrics-automatic = Automático
song-lyrics-automatic-hidden = oculta, porque o arquivo não tem letra para acompanhar
song-lyrics-automatic-shown = mostrada
song-lyrics-show = Sempre mostrar
song-lyrics-hide = Nunca mostrar
song-lyrics-note =
    A música toca de qualquer jeito. Desligue a letra de um arquivo cuja letra está fora de
    sincronia, traz anotações de quem fez o arranjo em vez da letra, ou é de outra música. A tela
    então mostra "sem letra" no canto. Monte o pacote de novo para aplicar esta mudança numa máquina.

package-tab-songs = Músicas
package-tab-sources = Fontes
package-tab-build = Montagem

song-file-says-nothing = (não definido no arquivo)
song-language-declared = Não definida, então esta música é tratada como { $name }. O cabeçalho do arquivo diz { $code }.
song-language-declared-default = Não definida, então esta música é tratada como { $name }. O cabeçalho do arquivo diz { $code }, que a maioria dos arquivos de karaokê usa, seja qual for a língua.
song-language-from-encoding = Não definida, então esta música é tratada como { $name }, com base na codificação da letra.
song-language-guessed = Não definida, então esta música é tratada como { $name }, detectada pela letra com { $percent }% de confiança.
song-language-unknown-code = O cabeçalho do arquivo diz { $code }, que não é um código de língua que esta versão reconheça.

song-transpose = Transpor
song-semitones = semitons, por padrão
song-notes = Anotações
song-correction-note = vale toda vez que esta música toca, aqui e na máquina

song-file-analysis = Análise do arquivo
song-file-info = Dados do arquivo
song-suitability-parts = letra { $lyrics }/3 - sincronia { $sync }/3 - canais { $channels }/2 - arranjo { $arrangement }/2
song-native-karaoke = Arquivo de karaokê de verdade.
song-your-rating = A sua nota
song-melody-channel = canal { $channel }
song-melody-channel-confidence = canal { $channel } ({ $percent }% de confiança)
song-melody-not-found = não encontrado
song-melody-no-candidates = não encontrado - nenhum instrumento toca nota alguma
song-melody-nothing-monophonic = não encontrado - nenhum canal toca uma nota por vez
song-melody-outside-vocal-range = não encontrado - todo canal que toca uma nota por vez está fora da extensão da voz
song-melody-silent-under-the-words = não encontrado - nenhum canal toca enquanto a letra é cantada
song-melody-no-supporting-evidence = não encontrado - nenhum canal que toca uma nota por vez acompanha a letra
song-melody-ambiguous = não encontrado - dois ou mais canais servem igualmente bem
song-format = Formato
column-length-full = Duração
song-content-label = Conteúdo
song-content = { $notes } notas em { $channels } canais - { $lines } linhas, { $syllables } sílabas
song-encoding = Codificação
song-encoding-guess = Isto é um palpite. Confira a letra na aba Letra e fixe a codificação certa se o texto estiver errado.
song-picture = Imagem
song-codecs = Codecs
song-audio = áudio
song-graphics-file = Arquivo de gráficos
song-graphics = Gráficos
song-cdg-length = a letra dura { $words }
song-cdg-audio = { $channels ->
    [0] { $channels } canais
    [one] { $channels } canal
   *[other] { $channels } canais
  }
song-cdg-graphics = { $tiles } blocos - { $packets } pacotes
song-cdg-unknown = { $count ->
    [0] { $count } pacotes usam uma instrução CD+G que esta versão não implementa.
    [one] { $count } pacote usa uma instrução CD+G que esta versão não implementa.
   *[other] { $count } pacotes usam uma instrução CD+G que esta versão não implementa.
  }
song-added = Adicionada em
song-hash = Hash
song-warnings = Avisos

song-files-heading = { $count ->
    [0] Arquivos no disco - { $count } cópias idênticas
    [one] Arquivos no disco
   *[other] Arquivos no disco - { $count } cópias idênticas
  }
song-no-files = Nenhum arquivo desta música está mais na pasta do acervo. Ela foi mantida porque um pacote ainda a inclui. Restaure a pasta e leia de novo, ou remova a música do pacote.
song-bytes = bytes
song-folder-title = todas as músicas desta pasta, subpastas incluídas
song-songs-in-folder = músicas nesta pasta
song-versions-heading = { $count ->
    [0] Outras versões - { $count }
    [zero] Outras versões
   *[other] Outras versões - { $count }
  }
song-no-other-versions = Nenhum outro arquivo aqui parece esta gravação.
song-other-versions-note = Estes arquivos têm conteúdo diferente, mas a mesma estrutura e o mesmo nome. A lista mostra um deles e oculta os outros, para você não organizar a mesma música duas vezes. Use os botões de tocar para conferir se são mesmo a mesma gravação.
song-test-play-version-title = ouvir, para saber se é a mesma gravação
song-not-the-same = Não é a mesma
song-not-the-same-title = nunca mais agrupar estas duas

song-tag-title = o que você digitar é convertido para minúsculas, e só letras ASCII, números e - são mantidos
song-no-favorites-defined = Nenhuma lista ainda.
song-save-favorites = Salvar as listas
song-no-packages = Em nenhum pacote.
song-as-number = com o número
song-add-to-package = Adicionar a um pacote
song-replace-number = Pôr no lugar do número
song-replace-in = em
song-replace = Trocar
song-replace-title = Dá a esta música o número que outra música tem num pacote. A outra música sai do pacote, e o número continua o mesmo.

song-decode-as = ler como
song-show = Mostrar
song-loading = carregando
song-text-events = Eventos de texto deste arquivo
song-show-raw = Mostrar o texto cru

song-channels = Canais
song-channel = Canal
song-instrument-in-file = Instrumento no arquivo
song-notes-column = Notas
song-track = Trilha
song-ignore-bank = Ignorar a seleção de banco
song-silence = Mudo
song-recentre-bend = Corrigir bend preso
song-recentre-bend-title = Esta parte aplica um bend numa nota e não o desfaz por completo, então as notas seguintes tocam desafinadas. Marque para zerar o bend antes dessas notas.
song-play-as = Tocar como
song-drums = bateria
song-no-melody = sem melodia
song-melody-is-this = a melodia está neste canal
song-a-kit = um kit, não um instrumento
song-save-corrections = Salvar as correções

## O que uma ação responde --------------------------------------------------------------

said-added-to-favorite = Adicionada a essa lista.
said-build-it-first = Monte o pacote primeiro. Ainda não há arquivo para instalar.
said-choose-a-favorite = Escolha uma lista primeiro.
said-corrections-saved = Correções salvas.
said-favorite-created = { $name } criada. Adicione músicas a ela pela página Músicas.
said-favorite-renamed = Renomeada para { $name }.
said-favorite-deleted = Excluída. As músicas dela não foram alteradas.
said-favorite-gone = Essa lista não existe mais. Recarregue a página.
said-filter-already-gone = Esse filtro já foi excluído.
said-filter-renamed = Renomeado para { $name }.
said-filter-saved = Salvo como { $name }.
said-filter-saved-not-drawn = { $name } foi salvo, mas a lista de filtros salvos não pôde ser atualizada: { $error }
said-filter-updated = { $name } foi atualizado.
said-forgotten = Removido.
said-in-no-favorites = Em nenhuma lista.
said-name-first = Digite um nome primeiro.
said-name-the-backup = Informe o arquivo de cópia de segurança a restaurar.
said-name-the-package = Dê um nome ao pacote primeiro.
said-no-folder-given = Nenhuma pasta foi informada.
said-no-folder-open = Nenhuma pasta está aberta.
said-no-numbers-to-clear = Não há números para limpar.
said-not-a-number = Isso não é um número.
said-now-number = Agora é o número { $number }.
said-choose-a-package = Escolha um pacote primeiro.
confirm-replace = O número { $number } em { $package } é { $old }. Colocar { $new } no lugar?
confirm-replace-favorites = { $count ->
    [0] Este pacote recebe as músicas das listas { $favorites }, então { $new } também entra no lugar nelas.
    [one] Este pacote recebe as músicas da lista { $favorites }, então { $new } também entra no lugar nela.
   *[other] Este pacote recebe as músicas das listas { $favorites }, então { $new } também entra no lugar nelas.
  }
said-replaced = { $new } agora é o número { $number } em { $package }, no lugar de { $old }.
said-replaced-in-favorites = Também entrou no lugar em { $favorites }.
said-replace-empty = Nenhuma música tem o número { $number } em { $package }.
said-replace-held = O número { $number } em { $package } está reservado para { $title }. Preencha-o na aba Músicas do pacote, com uma música que já está no pacote.
said-held-filled = O número { $number } está preenchido.
said-held-released = O número { $number } está liberado. A próxima sincronização pode dá-lo a outra música.
said-replace-same-song = Esta música já tem o número { $number } ali.
said-replace-already-in = Esta música já está nesse pacote, com o número { $number } em { $package }. Remova-a de lá primeiro, ou troque outra música por ela.
said-replace-merged = Esta música foi juntada a outra. Use a outra música.
said-replace-deleted = Esta música foi excluída. Restaure-a primeiro, ou escolha outra.
said-nothing-change = Nada a mudar.
said-nothing-is-ticked = Nenhuma música está selecionada.
said-nothing-matches-filter = Nada corresponde a esse filtro.
said-nothing-to-drop = Nada a remover: cada música dela é uma gravação diferente.
said-nothing-was-ticked = Nenhuma música foi selecionada.
said-opened-in-browser = Aberto no seu navegador.
said-package-created = { $name } criado. Abra-o para escolher as músicas e montá-lo.
said-package-deleted = Excluído. Os arquivos .kmpkg já montados não foram excluídos.
said-rated = Nota { $value }/10.
said-rating-cleared = Nota apagada.
said-lyrics-hidden = A letra não será mostrada enquanto esta música tocar.
said-lyrics-shown = A letra será mostrada enquanto esta música tocar.
said-lyrics-automatic = A letra é mostrada ou ocultada automaticamente.
said-removed-from-favorite = Removida dessa lista.
said-removed = Removida deste pacote. A música em si não foi alterada.
said-renumbered = { $count ->
    [0] { $count } músicas renumeradas a partir do primeiro número deste pacote, mantendo a ordem.
    [one] { $count } música renumerada a partir do primeiro número deste pacote, mantendo a ordem.
   *[other] { $count } músicas renumeradas a partir do primeiro número deste pacote, mantendo a ordem.
  }
said-saved = Salvo.
said-volume-format-refused = O nome do volume precisa conter {"{"}n{"}"} para o número, ou todos os volumes seriam gravados no mesmo arquivo. “{ $format }” não foi salvo.
said-saved-no-tags = Salvo. Nenhuma etiqueta é sugerida agora.
said-suggestion-pass-unfinished = a busca por repetidas não terminou
said-type-a-tag = Digite uma etiqueta primeiro.
said-unmerged = Desfeito. Ela volta a aparecer na lista de músicas.

## ...e o que uma ação responde quando conta alguma coisa ------------------------------

said-language-set = { $count ->
    [0] A língua de { $count } músicas foi definida.
    [one] A língua de { $count } música foi definida.
   *[other] A língua de { $count } músicas foi definida.
  }
said-tag-set = { $count ->
    [0] A etiqueta foi adicionada a { $count } músicas.
    [one] A etiqueta foi adicionada a { $count } música.
   *[other] A etiqueta foi adicionada a { $count } músicas.
  }
said-tag-removed = { $count ->
    [0] A etiqueta foi removida de { $count } músicas.
    [one] A etiqueta foi removida de { $count } música.
   *[other] A etiqueta foi removida de { $count } músicas.
  }
said-deleted = { $count ->
    [0] { $count } músicas excluídas.
    [one] { $count } música excluída.
   *[other] { $count } músicas excluídas.
  }
said-undeleted = { $count ->
    [0] { $count } músicas restauradas.
    [one] { $count } música restaurada.
   *[other] { $count } músicas restauradas.
  }
said-filed = { $count ->
    [0] { $count } músicas adicionadas.
    [one] { $count } música adicionada.
   *[other] { $count } músicas adicionadas.
  }
said-took-out = { $count ->
    [0] { $count } músicas removidas.
    [one] { $count } música removida.
   *[other] { $count } músicas removidas.
  }
said-re-reading = { $count ->
    [0] Relendo { $count } arquivos. Acompanhe na página Leitura.
    [one] Relendo { $count } arquivo. Acompanhe na página Leitura.
   *[other] Relendo { $count } arquivos. Acompanhe na página Leitura.
  }
said-cleared-numbers = { $count ->
    [0] { $count } números limpos.
    [one] { $count } número limpo.
   *[other] { $count } números limpos.
  }
said-not-a-tag = { $typed } não é uma etiqueta válida. Uma etiqueta só pode ter letras ASCII, números e hífens. Os acentos são removidos, então um o acentuado vira um o simples, mas outros caracteres não são permitidos.
said-encoding-pinned = { $encoding } fixada. Todo pacote montado com esta música vai usar esta codificação.
said-now-a-working-list = { $name } agora é uma lista de trabalho. As músicas dela não contam mais como estando numa favorita comum.
said-now-a-filing = { $name } voltou a ser uma favorita comum.
said-dropped-second-copies = { $count ->
    [0] { $count } entradas removidas. A melhor cópia de cada música continua na lista.
    [one] { $count } entrada removida. A melhor cópia de cada música continua na lista.
   *[other] { $count } entradas removidas. A melhor cópia de cada música continua na lista.
  }
said-grouping-done = { $groups } grupos de gravações repetidas encontrados, ocultando { $hidden } músicas ({ $pairs } pares).
said-version-refused = Uma versão precisa ter três números separados por pontos, como 1.0.0. “{ $version }” não foi salva.
said-start-number-refused = Os números das músicas de um pacote vão de 1 a { $highest }. A máquina acrescenta os milhares do pacote, então um primeiro número maior pertenceria a outro pacote. { $number } não foi salvo.
said-package-full = { $name } está cheio. Um pacote comporta { $highest } músicas.
said-name-has-no-file-name = { $name } não pode ser usado como nome de arquivo. Use um nome com letras ou números.
said-spec-written = { $count ->
    [0] { $file } salvo, com { $count } músicas. Você pode editá-lo em qualquer editor de texto e montá-lo com o km-pack, ou continuar montando por esta página, que não precisa do arquivo.
    [one] { $file } salvo, com { $count } música. Você pode editá-lo em qualquer editor de texto e montá-lo com o km-pack, ou continuar montando por esta página, que não precisa do arquivo.
   *[other] { $file } salvo, com { $count } músicas. Você pode editá-lo em qualquer editor de texto e montá-lo com o km-pack, ou continuar montando por esta página, que não precisa do arquivo.
  }
said-build-gone = { $file } não existe mais. Monte de novo.
said-import-uncurated = O arquivo está marcado como sem curadoria, e cada montagem deste pacote mantém essa marca.
said-imported-all = { $count ->
    [0] { $package } importado com { $count } músicas, todas associadas a arquivos desta pasta.
    [one] { $package } importado com { $count } música, associada a um arquivo desta pasta.
   *[other] { $package } importado com { $count } músicas, todas associadas a arquivos desta pasta.
  }
said-imported = { $count ->
    [0] { $package } importado com { $count } músicas.
    [one] { $package } importado com { $count } música.
   *[other] { $package } importado com { $count } músicas.
  }
said-machine-reached = Salvo. Conectado a “{ $name }” em { $url }.
said-machine-saved-no-answer = { $url } salvo, mas nenhuma máquina respondeu nesse endereço: { $why }
said-backup-written = { $file } salvo: { $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
  } com alterações feitas por você, e { $favorites ->
    [0] { $favorites } listas
    [one] { $favorites } lista
   *[other] { $favorites } listas
  }. Guarde o arquivo fora desta pasta. Ele contém o seu trabalho, que uma nova leitura não consegue recriar.
said-restored = { $songs ->
    [0] { $songs } músicas restauradas
    [one] { $songs } música restaurada
   *[other] { $songs } músicas restauradas
  }, { $filed } guardadas em { $favorites ->
    [0] { $favorites } listas novas
    [one] { $favorites } lista nova
   *[other] { $favorites } listas novas
  }, e { $merges ->
    [0] { $merges } junções registradas
    [one] { $merges } junção registrada
   *[other] { $merges } junções registradas
  }.
said-restored-later-format = Este arquivo foi gravado por uma versão mais nova (formato { $format }). Tudo o que esta versão entende foi restaurado.

## O que uma etiqueta diz sobre um filtro -------------------------------------------------

chip-by = de { $artist }
chip-starts-with = começa com { $letter }
chip-starts-with-a-number = começa com número
chip-starts-with-a-symbol = começa com símbolo
initial-any = qualquer
initial-symbol = símbolo
chip-suitability-high = adequação 8–10
chip-suitability-middle = adequação 5–7
chip-suitability-low = adequação abaixo de 5
chip-suitability-range = adequação { $range }
chip-score-set = { $name } preenchida
chip-score-unset = { $name } em branco
chip-score-at-least = { $name } ≥ { $score }
chip-melody-found = melodia encontrada
chip-melody-abstained = melodia sem resposta
chip-midi-only = só MIDI
chip-video-only = só vídeo
chip-cdg-only = só MP3+G
chip-language-unset = sem língua
chip-language-any = com alguma língua
chip-language-not = sem { $language }
chip-tag = etiqueta: { $tag }
chip-lyrics-per-syllable = letra por sílaba
chip-lyrics-per-line = letra por linha
chip-no-lyrics = sem letra
chip-in-favorite = em { $name }
chip-one-copy = uma cópia
chip-two-to-ten-copies = 2–10 cópias
chip-over-ten-copies = mais de 10 cópias
chip-added-day = adicionada no último dia
chip-added-week = adicionada nos últimos 7 dias
chip-added-month = adicionada nos últimos 30 dias
chip-added-over-month = adicionada há mais de 30 dias
chip-more-than-one-copy = mais de uma cópia

## ...e o resto do que uma ação responde --------------------------------------------------

said-no-address-yet = O programa ainda não sabe o próprio endereço.
said-nothing-ticked-on-disk = Nenhuma música está selecionada, ou nenhuma das selecionadas ainda tem arquivo no disco.
said-nothing-matching-on-disk = Nada corresponde a esse filtro, ou nenhuma das músicas encontradas ainda tem arquivo no disco.
said-titles-taken = { $count ->
    [0] O título de { $count } músicas veio do nome dos arquivos, e o artista foi limpo.
    [one] O título de { $count } música veio do nome do arquivo, e o artista foi limpo.
   *[other] O título de { $count } músicas veio do nome dos arquivos, e o artista foi limpo.
  }
said-titles-taken-short = { $count ->
    [0] O título de { $count } músicas veio do nome dos arquivos, e o artista foi limpo; { $short } não tinham nome de arquivo para usar.
    [one] O título de { $count } música veio do nome do arquivo, e o artista foi limpo; { $short } não tinha nome de arquivo para usar.
   *[other] O título de { $count } músicas veio do nome dos arquivos, e o artista foi limpo; { $short } não tinham nome de arquivo para usar.
  }
said-capitals-fixed = { $count ->
    [0] As maiúsculas de { $count } músicas foram corrigidas.
    [one] As maiúsculas de { $count } música foram corrigidas.
   *[other] As maiúsculas de { $count } músicas foram corrigidas.
  }
said-capitals-fixed-short = { $count ->
    [0] As maiúsculas de { $count } músicas foram corrigidas. { $short } já misturavam maiúsculas e minúsculas.
    [one] As maiúsculas de { $count } música foram corrigidas. { $short } já misturava maiúsculas e minúsculas.
   *[other] As maiúsculas de { $count } músicas foram corrigidas. { $short } já misturavam maiúsculas e minúsculas.
  }
said-artist-split = { $count ->
    [0] O artista foi tirado do título de { $count } músicas.
    [one] O artista foi tirado do título de { $count } música.
   *[other] O artista foi tirado do título de { $count } músicas.
  }
said-artist-split-short = { $count ->
    [0] O artista foi tirado do título de { $count } músicas. { $short } já tinham artista ou não tinham "-" no título.
    [one] O artista foi tirado do título de { $count } música. { $short } já tinha artista ou não tinha "-" no título.
   *[other] O artista foi tirado do título de { $count } músicas. { $short } já tinham artista ou não tinham "-" no título.
  }
said-nothing-ticked-is-midi = Nenhuma das músicas selecionadas é um arquivo MIDI. Músicas de vídeo e MP3+G sempre têm adequação 10, então não há o que comparar.
said-numbered = { $count ->
    [0] { $count } músicas numeradas, as melhores primeiro.
    [one] { $count } música numerada, a melhor primeiro.
   *[other] { $count } músicas numeradas, as melhores primeiro.
  }
said-numbered-skipped = { $count ->
    [0] { $count } músicas numeradas, as melhores primeiro. { $skipped } não são arquivos MIDI, então foram puladas.
    [one] { $count } música numerada, a melhor primeiro. { $skipped } não são arquivos MIDI, então foram puladas.
   *[other] { $count } músicas numeradas, as melhores primeiro. { $skipped } não são arquivos MIDI, então foram puladas.
  }
said-handed-to-opener = { $file } foi aberto com o aplicativo padrão no computador que está rodando o Package Builder. Se o seu navegador está em outro computador, use Baixar.
said-could-not-open = não foi possível abrir: { $why }
said-worker-died = a tarefa em segundo plano parou inesperadamente: { $why }
said-shown-again = Aparece na lista de novo, até a próxima busca por repetidas ocultá-la. Para manter as duas, marque o par como diferente.
said-pair-dismissed = Pronto. Estas duas não serão mais agrupadas, e as duas aparecem na lista de músicas.

## O que uma montagem, uma importação ou uma restauração relata -------------------------

said-package-needs-a-name = Um pacote precisa de um nome. O nome é o que você vê, e o ID é gerado.
said-default-language-set = Salvo. As músicas sem língua entram como { $code }. Isso só afeta o pacote, não as músicas.
said-default-language-cleared = Salvo. Uma música sem língua agora interrompe a montagem e aparece listada para você definir a língua dela.
said-package-made = { $count ->
    [0] { $package } criado com { $count } músicas. Monte-o pela página Pacotes.
    [one] { $package } criado com { $count } música. Monte-o pela página Pacotes.
   *[other] { $package } criado com { $count } músicas. Monte-o pela página Pacotes.
  }
said-package-made-sourced = Ele continua recebendo as músicas daquela lista, então não aparece quando você adiciona músicas a um pacote uma a uma. Use Sincronizar, na página dele, para mantê-lo em dia com a lista.
said-package-took-the-first = O filtro encontrou mais músicas do que um pacote comporta, então só as { $count } primeiras desta ordem foram adicionadas.
said-package-no-room = { $count ->
    [0] { $count } delas não couberam, porque o pacote não tem números livres.
    [one] { $count } delas não coube, porque o pacote não tem números livres.
   *[other] { $count } delas não couberam, porque o pacote não tem números livres.
  }
said-name-a-list = Escolha uma lista primeiro.
said-source-added = Agora recebe músicas de { $name }. Clique em Sincronizar para atualizar o pacote com as listas dele.
said-source-removed = Não recebe mais músicas de { $name }. As músicas que ela adicionou ficam até a próxima sincronização.
said-source-is-a-working-list = { $name } é uma lista de trabalho, e um pacote não pode receber músicas de uma lista de trabalho. Desligue a opção de lista de trabalho dela na página Favoritas, ou escolha outra lista.
said-sources-cleared = Este pacote não recebe mais músicas de nenhuma lista, então você pode voltar a adicionar músicas a ele uma a uma. As músicas que já estão nele continuam.
said-no-sources-to-sync = Este pacote não recebe músicas de nenhuma lista, então sincronizar o esvaziaria. Adicione uma lista primeiro.
said-nothing-to-sync = { $count ->
    [0] Já está em dia com as listas dele: { $count } músicas, nada a adicionar ou remover.
    [one] Já está em dia com as listas dele: { $count } música, nada a adicionar ou remover.
   *[other] Já está em dia com as listas dele: { $count } músicas, nada a adicionar ou remover.
  }
said-synced = Sincronizado: { $added } adicionadas, { $removed } removidas com os números reservados, { $kept } mantiveram os números.
said-sync-returned = { $count ->
    [0] { $count } delas recuperaram os números reservados.
    [one] { $count } delas recuperou o número reservado.
   *[other] { $count } delas recuperaram os números reservados.
  }
said-sync-new-volumes = { $count ->
    [0] As listas não cabem mais no pacote, então ele tem { $count } volumes novos.
    [one] As listas não cabem mais no pacote, então ele tem um volume novo.
   *[other] As listas não cabem mais no pacote, então ele tem { $count } volumes novos.
  }
said-sync-clashed = { $count ->
    [0] { $count } delas são outras cópias de músicas que já estão neste pacote. Elas foram mantidas, porque duas gravações de uma música podem ser músicas diferentes. Use Remover cópias extras na página Favoritas para remover as cópias extras.
    [one] { $count } delas é outra cópia de uma música que já está neste pacote. Ela foi mantida, porque duas gravações de uma música podem ser músicas diferentes. Use Remover cópias extras na página Favoritas para remover as cópias extras.
   *[other] { $count } delas são outras cópias de músicas que já estão neste pacote. Elas foram mantidas, porque duas gravações de uma música podem ser músicas diferentes. Use Remover cópias extras na página Favoritas para remover as cópias extras.
  }
said-package-is-sourced = { $count ->
    [0] Esse pacote recebe as músicas de { $favorites }, então uma música adicionada aqui seria removida na próxima sincronização. Adicione a música a uma dessas listas.
    [one] Esse pacote recebe as músicas de { $favorites }, então uma música adicionada aqui seria removida na próxima sincronização. Adicione a música a essa lista.
   *[other] Esse pacote recebe as músicas de { $favorites }, então uma música adicionada aqui seria removida na próxima sincronização. Adicione a música a uma dessas listas.
  }

said-build-stopped = Parou antes de gravar qualquer coisa. O pacote existente não foi alterado.
said-build-volume = Volume { $number }:
said-build-nothing-readable = Nada foi gravado: nenhuma música deste pacote pôde ser lida.
said-build-manifest-problems = Não foi gravado. O manifesto tem problemas:
said-build-unlanguaged = { $count ->
    [0] Não foi gravado. { $count } músicas estão sem língua, e toda música de um pacote precisa de uma:
    [one] Não foi gravado. { $count } música está sem língua, e toda música de um pacote precisa de uma:
   *[other] Não foi gravado. { $count } músicas estão sem língua, e toda música de um pacote precisa de uma:
  }
said-build-unlanguaged-ways-out = Escolha uma “Língua padrão” acima, que vale só para este pacote e não altera as músicas. Ou defina a língua delas na página Músicas: filtre pelas músicas sem língua na pasta delas e defina a língua de todas as músicas da lista.
said-build-written = { $count ->
    [0] { $file } gravado, versão { $version }, com { $count } músicas
    [one] { $file } gravado, versão { $version }, com { $count } música
   *[other] { $file } gravado, versão { $version }, com { $count } músicas
  }
said-build-listing-written = A lista das músicas está em { $file }.
said-build-re-encoded = { $count ->
    [0] { $count } vídeos recodificados
    [one] { $count } vídeo recodificado
   *[other] { $count } vídeos recodificados
  }
said-build-copied = { $count ->
    [0] { $count } copiados como estavam
    [one] { $count } copiado como estava
   *[other] { $count } copiados como estavam
  }
said-build-cdg-pairs = { $count ->
    [0] { $count } pares MP3+G
    [one] { $count } par MP3+G
   *[other] { $count } pares MP3+G
  }
said-build-ultrastar = { $count ->
    [0] { $count } músicas UltraStar
    [one] { $count } música UltraStar
   *[other] { $count } músicas UltraStar
  }
said-build-lrc = { $count ->
    [0] { $count } músicas LRC
    [one] { $count } música LRC
   *[other] { $count } músicas LRC
  }
said-build-left-out = { $count ->
    [0] { $count } músicas puladas:
    [one] { $count } música pulada:
   *[other] { $count } músicas puladas:
  }
said-and-more = ... e mais { $count }
said-import-unmatched = { $count ->
    [0] { $count } não puderam ser associadas a nenhum arquivo desta pasta:
    [one] { $count } não pôde ser associada a nenhum arquivo desta pasta:
   *[other] { $count } não puderam ser associadas a nenhum arquivo desta pasta:
  }
said-import-unreadable-language = { $count ->
    [0] { $count } músicas têm uma língua que esta versão não reconhece, então não foram importadas:
    [one] { $count } música tem uma língua que esta versão não reconhece, então não foi importada:
   *[other] { $count } músicas têm uma língua que esta versão não reconhece, então não foram importadas:
  }
said-install-already-in-catalog = { $count ->
    [0] { $count } músicas já estão no catálogo:
    [one] { $count } música já está no catálogo:
   *[other] { $count } músicas já estão no catálogo:
  }
said-restore-unmatched = { $count ->
    [0] { $count } músicas do arquivo não estão nesta pasta. Leia a pasta e restaure de novo:
    [one] { $count } música do arquivo não está nesta pasta. Leia a pasta e restaure de novo:
   *[other] { $count } músicas do arquivo não estão nesta pasta. Leia a pasta e restaure de novo:
  }
said-restore-rejected = { $count ->
    [0] { $count } valores que esta versão não aceita:
    [one] { $count } valor que esta versão não aceita:
   *[other] { $count } valores que esta versão não aceita:
  }
said-type-the-password = Digite a senha da máquina primeiro.
said-signed-in-with-saved = Conectado com a senha salva neste computador.
said-signed-in-remembered = Conectado. Este computador vai lembrar a senha desta máquina.
said-signed-in-not-written = Conectado. A senha não foi salva.
said-signed-out = Desconectado. Nenhuma senha fica salva para esta máquina.

said-package-name-taken = Já existe um pacote chamado { $name }. Dê outro nome a este.
said-debugging-on = A depuração estará ligada depois que esta máquina reiniciar. Até lá, o teste de músicas não funciona.
said-debugging-off = A depuração estará desligada depois que esta máquina reiniciar.

## Quando algo dá errado ---------------------------------------------------------------

db-error-sqlite = O banco de dados retornou um erro: { $why }
db-error-not-found = Não existe { $what } aqui.
db-error-no-folder = Nenhuma pasta está aberta.
db-error-busy = O banco de dados está ocupado salvando alterações. Tente novamente em um instante.

# A página em que uma navegação recusada se transforma. A frase acima é o que ela mostra; estas são
# as palavras ao redor, e os dois controles são a saída que uma frase sozinha não tinha.
error-page-title = Não foi possível carregar esta página
error-try-again = Tentar de novo
error-back-to-songs = Ir para as músicas
error-will-retry = Esta página tenta de novo automaticamente a cada poucos segundos.
app-error-unreachable = A máquina de karaokê não responde em { $url } ({ $why }).
app-error-unexpected = A máquina de karaokê respondeu { $status }: { $body }
said-folder-not-listed = Não foi possível listar a pasta: { $why }
row-path-copies = { $path }
    { $count } cópias

## A janela que uma falha antes da página mostra -------------------------------------------

window-could-not-start = { $program } não conseguiu iniciar

said-machine-reached-at = Conectado a “{ $name }” em { $url }.
said-machine-holds = { $count ->
    [0] Ela tem { $count } músicas instaladas.
    [one] Ela tem { $count } música instalada.
   *[other] Ela tem { $count } músicas instaladas.
  }
said-machine-stale = Nenhuma máquina responde neste endereço há seis horas ou mais. Se este acervo mudou de computador, clique em Procurar e escolha uma máquina desta rede.
