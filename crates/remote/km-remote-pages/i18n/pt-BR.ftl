# O que o controle do cantor diz.
#
# Tradução de `en.ftl`, que é onde toda mensagem é escrita primeiro.
#
# **Isto é lido num celular, numa festa, por alguém segurando um microfone.** Curto e simples vence
# completo e cuidadoso — um aviso fica quatro segundos na tela.

## Recusas

error-unavailable = A máquina não pode fazer isso agora.
error-queue-full = A fila está cheia.
error-name-taken = Outro cantor já usa esse nome. Digite outro na aba Configuração.
error-name-required = Esta máquina precisa do seu nome. Digite na aba Configuração.
error-unnamed-taken = Este celular já tem um cantor sem nome. Digite um nome na aba Configuração.
error-device-full = Este celular já tem todos os cantores que a máquina permite.
error-singers-full = A máquina já tem todos os cantores que comporta.
error-singer-requests-full = Você já tem todas as músicas em espera que a máquina permite.
error-requests-full = A máquina já guarda todas as músicas que consegue.
error-request-finished = Essa música já saiu da fila.
error-requests-closed = A noite está encerrada. Não entram mais músicas.
error-request-not-waiting = Essa música não está mais esperando.
error-unauthorized = Isto precisa de um código. Digite um na aba Configuração.
browse-back = Voltar para as músicas
error-not-found = Isso não está mais aí.
error-not-acknowledged = Enviado, mas a máquina não confirmou.
error-failed = Não deu certo. Tente de novo.

# Aqui está a razão de `$kind` ser um argumento e não parte da frase: o artigo concorda com o
# substantivo, e `uma música em vídeo` não sai de nenhuma tradução de `a video song has no key`.
error-no-key = { $kind ->
    [midi] Esta música não tem tom para mudar.
    [video] Esta máquina não muda o tom de uma música em vídeo.
    [cdg] Esta máquina não muda o tom de uma música MP3+G.
    [ultrastar] Esta máquina não muda o tom de uma música UltraStar.
    [lrc] Esta máquina não muda o tom de uma música LRC.
   *[other] Esta música não tem tom para mudar.
 }
error-no-tempo = { $kind ->
    [video] Esta máquina não muda o ritmo de uma música em vídeo.
    [cdg] Esta máquina não muda o ritmo de uma música MP3+G.
    [ultrastar] Esta máquina não muda o ritmo de uma música UltraStar.
    [lrc] Esta máquina não muda o ritmo de uma música LRC.
   *[other] Esta música não tem ritmo para mudar.
 }
error-no-melody = { $kind ->
    [video] Uma música em vídeo não tem melodia guia.
    [cdg] Uma música MP3+G não tem melodia guia.
    [ultrastar] Uma música UltraStar não tem melodia guia.
    [lrc] Uma música LRC não tem melodia guia.
   *[other] Esta música não tem melodia guia.
 }
error-no-melody-channel = Não foi possível achar o canal de melodia nesta música.

error-nothing-playing = Nada está tocando.
error-nothing-loaded = Nenhuma música está carregada.
error-nothing-queued = A fila está vazia. Escolha uma música primeiro.
error-no-sound = Esta máquina não está produzindo som. Fale com o administrador.
error-library-offline = A biblioteca de músicas não está acessível.

error-no-favorites = Este controle não guarda favoritas.
error-no-demo = Esta máquina não tem modo demonstração.
error-player-offline = O aparelho de karaokê não está conectado.

## A barra de abas
#
# Uma palavra cada, lida de relance embaixo de um ícone.

tab-songs = Músicas
tab-now = Tocando
tab-queue = Fila
tab-setup = Configuração
tab-packages = Pacotes

## Títulos de página


## A lista de músicas

search-clear = Limpar a busca
filter-initial = Primeira letra
filter-language = Idioma
filter-all = Todos
filter-tags = Tags
filter-tag-add = Adicionar tag
filter-tag-remove = Remover tag
filter-tags-clear = Limpar tudo
load-more = Carregar mais
book-link = A lista de músicas, em PDF
youtube-link = Procurar no YouTube

## As ações de uma música

song-queue = Colocar na fila
song-plain = Colocar sem cantor
song-play-now = Tocar agora
song-for-singer = Adicionar para um cantor na aba do anfitrião
song-play-next = Tocar em seguida
song-favorite = Adicionar às favoritas
song-favorited = Está numa pasta de favoritas
song-unfavorite = Tirar desta pasta
song-more-folders = Adicionar a mais de uma…
row-actions = Controles por música
row-actions-extra = Controles extras

## A fila

queue-move-up = Subir
queue-move-down = Descer
queue-remove = Tirar da fila
queue-empty-hint = A fila está vazia. Ache uma música na aba Músicas e toque em
queue-wait-minutes = ~{ $minutes } min
queue-wait-soon = < 1 min
singing-as = Cantando como
singer-change = Trocar
singer-name = Nome com que suas músicas entram na fila
singer-placeholder = seu nome
access-level = Este celular pode:
access-view = Só assistir
access-request = Pedir músicas
access-queue = Pedir músicas, e mudar tom e andamento
access-control = Tudo isso, pular e tocar agora
access-host = Tudo isso, e a aba do anfitrião
access-admin = Tudo
access-code = Um código do dono
access-code-placeholder = código
access-code-use = Usar
access-code-open = Digitar código
access-code-wrong = Esse código não está certo.

## Tocando agora

transport-show = Mostrar controles
transport-play = Tocar
transport-pause = Pausar
transport-stop = Parar
transport-skip = Pular para a próxima
transport-restart = Reiniciar a música
control-key = Tom
control-key-up = Subir tom
control-key-down = Descer tom
control-tempo = Ritmo
control-faster = Mais rápido
control-slower = Mais devagar
control-music = Música
control-volume = Volume da música
control-melody = Melodia guia
nobody-singing = Música de demonstração
play-something = Iniciar
demo-hint = Modo demonstração — escolha uma música e ela começa na hora
pinned = fixado
reset = voltar ao normal

## Favoritas

folder-new = Nova pasta…
folder-new-name = Nome da nova pasta
folder-add = Adicionar
folder-done = Pronto
folder-close = Fechar

## A máquina

tab-machine = Máquina
tab-book = Livro
machine-none = Nenhuma máquina selecionada
machine-address = O endereço da máquina
machine-address-example = 192.168.1.5
machine-save = Salvar
machine-use = Usar esta
machine-use-instead = Usar esta no lugar
machine-change = Trocar…
machine-rescan = Procurar novamente
machine-also-on-network = Também na rede:
machine-open-browser = Abrir no navegador
machine-open-browser-title = abrir o controle padrão desta máquina no seu navegador
connected = Conectado à máquina de karaokê
not-connected = Sem conexão
reconnecting = Reconectando…
went-wrong = Alguma coisa deu errado.



## Idioma

language-picker = Idioma

## Os modos de busca

mode-songs = Músicas
mode-artists = Artistas
# Um símbolo, não uma palavra. Não traduzir.
mode-favorites = ★
search-placeholder-songs = Música ou número
search-placeholder-artists = Artista
search-placeholder-favorites = Pasta

## O que a lista diz sobre si mesma

# `mostrando 112` em vez de `112 mostradas`: a lista pode ser de músicas, de artistas ou de pastas,
# e um particípio concordaria com uma delas e erraria as outras.

list-count-shown = mostrando { $count }
list-count-of = { $showing } de { $total }

empty-songs = Nenhuma música. Algum pacote está instalado?
empty-search = Nada corresponde a “{ $query }”.
empty-initial = Nenhuma música começa com { $initial }.
empty-initial-search = Nada que comece com { $initial } corresponde a “{ $query }”.
empty-folder = { $folder } está vazia.
empty-folder-initial = Nada em { $folder } começa com { $initial }.
empty-folder-search = Nada em { $folder } corresponde a “{ $query }”.
empty-artists = Nenhum artista. Algum pacote está instalado?
empty-artists-search = Nenhum artista corresponde a “{ $query }”.
empty-artists-initial = Nenhum artista começa com { $initial }.
empty-artists-initial-search = Nenhum artista que comece com { $initial } corresponde a “{ $query }”.
empty-folders = Nenhuma favorita ainda. Toque na ☆ de uma música para criar uma pasta.
empty-folders-search = Nenhuma pasta corresponde a “{ $query }”.

## O que está tocando

now-nothing-playing = Nada tocando
now-up-next = A seguir
now-singer-for = para
song-position = Quanto da música já tocou

## O cartão da máquina, e a faixa acima dele

machine-how-asked-for = pedida
machine-how-remembered = lembrada
machine-how-moved = mesma máquina, endereço novo
machine-how-adopted = achada na rede
machine-how-chosen = escolhida

machine-connected = Conectado
machine-rescan-button = Procurar de novo na rede
machine-refresh = Atualizar a lista de músicas
machine-pin-hint = Uma máquina informada aqui fica salva mesmo quando está desligada. Procure de novo para buscar na rede.
banner-unreachable = A máquina de karaokê não está acessível.
banner-retrying = tentando

machine-songs-copied =
    { $count ->
        [0] { $count } músicas nesta cópia
        [one] { $count } música nesta cópia
       *[other] { $count } músicas nesta cópia
    }

## Contando músicas

count-songs =
    { $count ->
        [0] { $count } músicas
        [one] { $count } música
       *[other] { $count } músicas
    }

## Miudezas

toggle-on = Ligada
toggle-off = Desligada

song-unfavorite-confirm = Tirar “{ $title }” desta pasta?

## O que o botão de uma linha deixa para trás

badge-queued = na fila
badge-waiting = esperando
badge-next-up = é a próxima
badge-playing = tocando
badge-sent = enviada

## O que uma ação numa música diz

queued-song = Na fila: { $title }
asked-waiting = { $title } está esperando. Entra na fila quando sua música começar.
playing-next-song = Toca em seguida: { $title }
playing-now-song = Tocando agora: { $title }
queued-not-moved = { $title } entrou na fila, mas não deu para enviar.
next-not-started = { $title } é a próxima, mas não deu para iniciar.
demo-starting = Começando uma música…

## Escolhendo a máquina

machine-not-chooseable = Este controle não pode trocar de máquina.
machine-type-address = Digite um endereço primeiro.
machine-offer-gone = Essa máquina não está mais disponível.
machine-found-named = Achamos { $name } em { $url }.
machine-found = Achamos { $url }.
machine-scan-nothing = Nenhuma máquina respondeu na rede. Continuando no mesmo endereço.
machine-scan-already = A máquina encontrada na rede é a que você já está usando.
machine-scan-kept = Continuando na mesma máquina.

machine-more-answered =
    { $count ->
        [0] Mais { $count } responderam.
        [one] Mais uma respondeu.
       *[other] Mais { $count } responderam.
    }


singer-set = Você está cantando como { $name }.
singer-cleared = Suas músicas vão entrar na fila sem nome.
singer-keeps-name = Um cantor fica com o nome. Digite outro para trocar.
singer-choose = Quem está cantando
singer-add = Adicionar outro cantor neste celular
singer-add-placeholder = o nome dele
singer-add-use = Adicionar
singer-add-needs-name = Outro cantor precisa de um nome.
singer-guest = Convidado { $number }
singer-unnamed = Convidado

## Uma música que alguém já tem

ask-again-queued = Já está na fila.
ask-again-anyway = Pedir mesmo assim
ask-again-no = Deixar

## A aba do anfitrião

tab-host = Anfitrião
host-singer = Para
host-singer-placeholder = o nome do cantor
host-pick-singer = Adicionar a próxima música para este cantor
host-song = Música
host-song-placeholder = título ou artista
host-add = Colocar para este cantor
host-no-songs = Nenhuma música encontrada.
host-needs-singer = Digite primeiro o nome do cantor.
host-added-queued = { $title } entrou na fila para { $name }.
host-added-waiting = { $title } espera a vez de { $name }.
host-accepting-on = Os celulares podem pedir músicas.
host-accepting-off = Encerrado. Os celulares não podem pedir músicas.
host-accepting-stop = Parar de aceitar pedidos
host-accepting-start = Voltar a aceitar pedidos
host-waiting = Esperando a vez
host-waiting-none = Nada esperando.
host-accept = Colocar no fim da fila
host-accept-next = Colocar como a próxima
host-decline = Recusar
host-singers = Cantores
host-singers-none = Ninguém pediu música.
host-no-phone = sem celular
host-singer-counts = { $sung } cantadas, { $queued } na fila, { $waiting } esperando
host-reissue = Passar para um celular
host-merge = Juntar com
host-remove = Remover
host-kept = A máquina guardou uma noite anterior e está esperando. A fila e os cantores aqui são daquela noite.
host-kept-continue = Continuar esta noite
host-reset = Começar uma nova noite
host-reset-hint = Isto esvazia a fila, os pedidos e os cantores. A música que está tocando continua.
host-reset-confirm = Esvaziar tudo

## As músicas que este celular pediu

mine-heading = Suas músicas
mine-queue-heading = A fila completa
mine-withdraw = Retirar esta música
request-waiting = Esperando a sua vez
request-queued = Na fila, lugar { $place }
request-accepted = Na fila
request-played = Começou
request-playing = Tocando agora
request-declined = Tirada da fila
request-withdrawn = Retirada
package-flag-uncurated = sem curadoria
package-flag-linked = vinculado
packages-shown = Pacotes na minha lista de músicas
packages-shown-hint = Um pacote desmarcado fica fora das buscas, dos artistas e dos filtros neste celular. O número da música e os seus favoritos ainda encontram as músicas dele.
packages-hidden-saved = Sua lista de músicas deixa de fora os pacotes desmarcados.
packages-all-shown = Sua lista de músicas mostra todos os pacotes.
empty-hidden-packages = Os pacotes que você ocultou em Configuração, Pacotes não entram na busca.
folder-needs-name = Digite um nome.
folder-made = Pasta { $folder } criada.
folder-renamed = Renomeada para { $folder }.
folder-deleted = Pasta apagada.
favorite-added = Adicionada a { $folder }.
favorite-removed = Removida de { $folder }.
favorite-removed-short = Tirada.

## O que este aparelho diz de si mesmo

offline-not-answering = A máquina de karaokê não está respondendo.
offline-none-found = Nenhuma máquina de karaokê foi achada ainda.
offline-stream-closed = A máquina de karaokê encerrou a conexão.
connection-looking = Procurando uma máquina de karaokê…
connection-connecting = Conectando…
folder-name-taken = Já existe uma pasta com esse nome.
folder-only-one = Esta é a única pasta. Renomeie-a em vez de apagar.

share-error-format = Isso não é um código de favoritas.
share-error-damaged = Esse código está danificado. Leia ou copie ele de novo.
share-error-empty = Não tem nenhuma música nesta pasta para compartilhar.
share-error-too-large = Esta pasta é grande demais para um código só. Copie o texto em vez disso.

backup-error-not-ours = Esse não é um arquivo de favoritas.
backup-error-damaged = Não foi possível ler esse arquivo.
backup-error-empty = Não tem nenhuma música nesse arquivo.
backup-error-too-large = Esse arquivo é grande demais para ser um backup de favoritas.
backup-error-no-file = Nenhum arquivo foi escolhido.

step-back = Voltar
step-exit = Voltar para as favoritas

share-link = Compartilhar
backup-link = Backup
backup-setup-sub = Salvar suas favoritas em um arquivo, ou restaurar a partir de um

owner-page-link = Configurar esta máquina
owner-page-sub = Músicas, imagens, som e o nome dela. Pede a senha da máquina

share-send = Enviar
share-send-sub = Mostrar um código para o outro aparelho ler
share-receive = Receber
share-title = Compartilhar { $folder }
share-receive-sub = Ler um código e adicionar as músicas dele em { $folder }
share-one-way =
    As músicas só são adicionadas — nada é removido em nenhum dos aparelhos, e ler o mesmo código
    duas vezes não muda nada. Isso leva { $folder } em uma direção só, então faça nos dois sentidos
    para os dois aparelhos ficarem iguais.

share-code-hint = No outro aparelho, abra a mesma pasta, escolha Receber e aponte para isso.
share-cant-scan = Não consegue ler?
share-code-copy = Copie isso e cole em Receber no outro aparelho.
share-too-dense = Músicas demais para um código só. Copie o texto abaixo em vez disso.
share-code-alt = Código de { $folder }

share-camera-start = Ligar a câmera
share-camera-stop = Desligar a câmera
share-camera-starting = Ligando a câmera…
share-camera-got-it = Código lido…
share-camera-refused = A câmera não foi permitida. Ligue ela para este app nas configurações do sistema, ou use “Não consegue ler?” abaixo.
share-camera-none = Nenhuma câmera foi encontrada. Use “Não consegue ler?” abaixo.
share-camera-failed = Não foi possível ligar a câmera. Use “Não consegue ler?” abaixo.
share-point-at = Aponte para o código mostrado no outro aparelho. As músicas dele vão para { $folder }.
share-paste-hint = Cole o código mostrado embaixo do código do outro aparelho.
share-continue = Continuar

share-confirm-add = Adicionar em { $folder }
share-confirm-mismatch = Este código veio de { $from }, e você está adicionando em { $into }.
share-scan-another = Ler outro código

favorites-added =
    { $added ->
        [0] { $added } músicas adicionadas
        [one] { $added } música adicionada
       *[other] { $added } músicas adicionadas
    }
favorites-already-here =
    { $count ->
        [0] { $count } já estavam aqui
        [one] { $count } já estava aqui
       *[other] { $count } já estavam aqui
    }
favorites-left-out =
    { $count ->
        [0] { $count } músicas não estão na lista deste aparelho, então elas ficaram de fora.
        [one] Uma música não está na lista deste aparelho, então ela ficou de fora.
       *[other] { $count } músicas não estão na lista deste aparelho, então elas ficaram de fora.
    }
favorites-not-here =
    { $count ->
        [0] { $count } músicas desta pasta não estão nesta máquina.
        [one] Uma música desta pasta não está nesta máquina.
       *[other] { $count } músicas desta pasta não estão nesta máquina.
    }
favorites-missing-package =
    { $count ->
        [0] { $count } músicas vêm de pacotes que este aparelho não tem: { $codes }.
        [one] Uma música vem de um pacote que este aparelho não tem: { $codes }.
       *[other] { $count } músicas vêm de pacotes que este aparelho não tem: { $codes }.
    }
favorites-missing-recording =
    { $count ->
        [0] { $count } músicas não estão em nenhum pacote daqui: { $codes }.
        [one] Uma música não está em nenhum pacote daqui: { $codes }.
       *[other] { $count } músicas não estão em nenhum pacote daqui: { $codes }.
    }
count-folders =
    { $count ->
        [0] { $count } pastas
        [one] { $count } pasta
       *[other] { $count } pastas
    }
share-open-folder = Abrir { $folder }
share-return-leg =
    Este aparelho já tem elas. Para os dois ficarem iguais, mostre o código desta pasta aqui e
    receba ele no outro.
share-show-code = Mostrar o código desta pasta

backup-title = Backup
backup-save = Salvar um backup
backup-save-sub = { $songs } em { $folders }, em um arquivo só
backup-nothing = Ainda não tem nenhuma favorita aqui, então não tem nada para salvar.
backup-restore = Restaurar de um arquivo
backup-restore-sub = Adicionar o conteúdo de um backup salvo às suas favoritas
backup-add-only =
    Restaurar só adiciona. As pastas que estiverem faltando são criadas, as músicas que já estão
    aqui ficam como estão, e nada é removido. Então restaurar o mesmo arquivo duas vezes não muda
    nada na segunda.
backup-restore-title = Restaurar favoritas
backup-choose-hint =
    Escolha um arquivo salvo por Salvar um backup — neste aparelho, ou no Arquivos, no Dropbox ou no
    Drive. Tudo que está nele é adicionado ao que já está aqui; nada é removido, e as pastas que
    estiverem faltando são criadas.
backup-paste = Colar em vez disso
backup-paste-hint = Abra o arquivo de backup, copie tudo que está nele e cole aqui.
backup-restore-button = Restaurar
backup-read-from = { $read } lidas de { $folders }
backup-folders-created =
    { $count ->
        [0] { $count } pastas criadas
        [one] { $count } pasta criada
       *[other] { $count } pastas criadas
    }
backup-unreadable =
    { $count ->
        [0] { $count } linhas do arquivo não eram números de música, então elas foram ignoradas.
        [one] Uma linha do arquivo não era um número de música, então ela foi ignorada.
       *[other] { $count } linhas do arquivo não eram números de música, então elas foram ignoradas.
    }
backup-format-newer = Esse arquivo foi feito por uma versão mais nova. Parte dele não pôde ser lida.
backup-unchanged =
    Nada foi removido, e o arquivo está do mesmo jeito — restaurar ele de novo não adicionaria nada.
backup-open-favorites = Abrir favoritas

machine-now-using = Usando { $url } agora.
machine-copy-current =
    { $count ->
        [0] Já está em dia — { $count } músicas.
        [one] Já está em dia — { $count } música.
       *[other] Já está em dia — { $count } músicas.
    }
machine-copy-imported =
    { $count ->
        [0] { $count } músicas copiadas da máquina.
        [one] { $count } música copiada da máquina.
       *[other] { $count } músicas copiadas da máquina.
    }
machine-copy-not-answering = Ela ainda não está respondendo. Será usada assim que responder.

# Uma versão nova, na aba Configuração do controle instalado.
updates-heading = Versões novas
updates-found = Saiu a versão { $version }.
updates-download = Baixar { $name }
updates-release-page = O que há de novo, e os downloads
updates-skip = Pular esta versão
updates-checking = Verificando agora…
updates-failed = Não foi possível acessar a página de versões. Verifique a rede e tente de novo.
updates-current = Esta é a versão mais nova, { $version }.
updates-checked-on = Última verificação em { $date }.
updates-check-now = Verificar agora
updates-automatic = Verificar uma vez por dia
updates-declined = Esta execução não verifica sozinha. Verificar agora continua funcionando.
