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
error-name-required = É preciso um nome. Digite o seu na aba Configuração.
error-unnamed-taken = Este celular já tem um cantor sem nome. Digite um nome na aba Configuração.
error-device-full = Este celular atingiu o número máximo de cantores.
error-singers-full = O número máximo de cantores foi atingido.
error-singer-requests-full = Você atingiu o número máximo de músicas em espera.
error-requests-full = Há músicas demais em espera. Tente de novo mais tarde.
error-request-finished = Essa música não está mais na fila.
error-requests-closed = Os pedidos de música estão encerrados.
error-request-not-waiting = Essa música não está mais esperando.
error-unauthorized = É preciso um código. Digite na aba Configuração.
browse-back = Voltar para as músicas
error-not-found = Não encontrado.
error-not-acknowledged = Enviado, mas a máquina não confirmou.
error-failed = Não deu certo. Tente de novo.

# Aqui está a razão de `$kind` ser um argumento e não parte da frase: o artigo concorda com o
# substantivo, e `uma música em vídeo` não sai de nenhuma tradução de `a video song has no key`.
error-no-key = { $kind ->
    [midi] Esta música não tem tom para mudar.
    [video] Não é possível mudar o tom de músicas em vídeo.
    [cdg] Não é possível mudar o tom de músicas MP3+G.
    [ultrastar] Não é possível mudar o tom de músicas UltraStar.
    [lrc] Não é possível mudar o tom de músicas LRC.
   *[other] Esta música não tem tom para mudar.
 }
error-no-tempo = { $kind ->
    [video] Não é possível mudar o ritmo de músicas em vídeo.
    [cdg] Não é possível mudar o ritmo de músicas MP3+G.
    [ultrastar] Não é possível mudar o ritmo de músicas UltraStar.
    [lrc] Não é possível mudar o ritmo de músicas LRC.
   *[other] Esta música não tem ritmo para mudar.
 }
error-no-melody = { $kind ->
    [video] Uma música em vídeo não tem melodia guia.
    [cdg] Uma música MP3+G não tem melodia guia.
    [ultrastar] Uma música UltraStar não tem melodia guia.
    [lrc] Uma música LRC não tem melodia guia.
   *[other] Esta música não tem melodia guia.
 }
error-no-melody-channel = Não foi possível encontrar a melodia guia nesta música.

error-nothing-playing = Nada está tocando.
error-nothing-loaded = Nenhuma música está carregada.
error-nothing-queued = A fila está vazia. Escolha uma música e adicione primeiro.
error-no-sound = Esta máquina não está produzindo som. Fale com o administrador.
error-library-offline = A biblioteca de músicas não está acessível.

error-no-favorites = Favoritas não estão disponíveis neste controle.
error-no-demo = Esta máquina não pode iniciar uma música de demonstração.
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
book-link = Livro de músicas (PDF)
youtube-link = Procurar no YouTube

## As ações de uma música

song-queue = Adicionar à fila
song-plain = Adicionar sem cantor
song-play-now = Tocar agora
song-for-singer = Adicionar para um cantor na aba Anfitrião
song-play-next = Tocar em seguida
song-favorite = Adicionar às favoritas
song-favorited = Numa pasta de favoritas
song-unfavorite = Remover desta pasta
song-more-folders = Adicionar a mais pastas…
row-actions = Mostrar os controles de cada música
row-actions-extra = Mostrar mais controles

## A fila

queue-move-up = Subir
queue-move-down = Descer
queue-remove = Remover
queue-empty-hint = A fila está vazia. Ache uma música na aba Músicas e pressione
queue-wait-minutes = ~{ $minutes } min
queue-wait-soon = < 1 min
singing-as = Cantando como
singer-change = Trocar
singer-name = Seu nome na fila
singer-placeholder = seu nome
access-level = Este celular pode:
access-view = Só visualizar
access-request = Pedir músicas
access-queue = Pedir músicas e mudar tom e ritmo
access-control = Tudo acima, mais pular e tocar agora
access-host = Tudo acima, mais a aba Anfitrião
access-admin = Tudo
access-control-alone = Pedir músicas, mudar tom e ritmo, pular e tocar uma música agora
access-host-alone = Usar todos os controles e conduzir a noite na aba Anfitrião
access-code = Código de acesso
access-code-placeholder = código
access-code-use = Usar
access-code-open = Digitar código
access-code-wrong = Código incorreto.

## Tocando agora

transport-show = Mostrar controles
transport-play = Tocar
transport-pause = Pausar
transport-stop = Parar
transport-skip = Pular para a próxima
transport-restart = Reiniciar a música
transport-skip-short = Pular
transport-restart-short = Reiniciar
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
demo-hint = Música de demonstração. Adicione uma música à fila e ela começa na hora.
pinned = fixado
reset = redefinir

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
machine-address = Endereço da máquina
machine-address-example = 192.168.1.5
machine-save = Salvar
machine-use = Usar esta
machine-use-instead = Usar esta no lugar
machine-change = Trocar…
machine-rescan = Procurar novamente
machine-also-on-network = Também na rede:
machine-open-browser = Abrir no navegador
machine-open-browser-title = Abrir o controle próprio desta máquina no navegador
connected = Conectado à máquina de karaokê
not-connected = Sem conexão
reconnecting = Reconectando…
went-wrong = Alguma coisa deu errado.



## Idioma

language-picker = Idioma

## Os modos de busca

mode-songs = Músicas
mode-artists = Artistas
# A página desenha uma estrela antes desta palavra.
mode-favorites = Favoritas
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
empty-folders = Nenhuma favorita ainda. Pressione a ☆ de uma música para criar uma pasta.
empty-folders-search = Nenhuma pasta corresponde a “{ $query }”.

## O que está tocando

now-nothing-playing = Nada tocando
now-up-next = A seguir
now-singer-for = para
song-position = Quanto da música já tocou

## O cartão da máquina, e a faixa acima dele

machine-how-asked-for = digitada
machine-how-remembered = lembrada
machine-how-moved = mesma máquina, endereço novo
machine-how-adopted = achada na rede
machine-how-chosen = escolhida

machine-connected = Conectado
machine-rescan-button = Procurar de novo na rede
machine-refresh = Atualizar a lista de músicas
machine-pin-hint = Um endereço digitado aqui fica salvo, mesmo com a máquina desligada. Para buscar na rede outra vez, pressione Procurar de novo na rede.
banner-unreachable = A máquina de karaokê não está acessível.
banner-retrying = tentando

machine-songs-copied =
    { $count ->
        [0] { $count } músicas salvas neste aparelho
        [one] { $count } música salva neste aparelho
       *[other] { $count } músicas salvas neste aparelho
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

song-unfavorite-confirm = Remover “{ $title }” desta pasta?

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
queued-not-moved = { $title } entrou na fila, mas não foi possível adiantá-la.
next-not-started = { $title } é a próxima, mas não foi possível iniciá-la.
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
singer-keeps-name = O nome de um cantor não pode ser apagado. Digite um novo para trocar.
singer-choose = Quem está cantando
singer-add = Adicionar outro cantor neste celular
singer-add-placeholder = o nome dele
singer-add-use = Adicionar
singer-add-needs-name = Digite um nome para o novo cantor.
singer-guest = Convidado { $number }
singer-unnamed = Convidado

## Uma música que alguém já tem

ask-again-queued = Já está na fila.
ask-again-anyway = Pedir mesmo assim
ask-again-no = Cancelar

## A aba do anfitrião

tab-host = Anfitrião
host-singer = Para
host-singer-placeholder = o nome do cantor
host-pick-singer = Adicionar a próxima música para este cantor
host-song = Música
host-song-placeholder = título ou artista
host-add = Adicionar para este cantor
host-no-songs = Nenhuma música encontrada.
host-needs-singer = Digite primeiro o nome do cantor.
host-added-queued = { $title } entrou na fila para { $name }.
host-added-waiting = { $title } espera a vez de { $name }.
host-accepting-on = Os celulares podem pedir músicas.
host-accepting-off = Pedidos encerrados. Os celulares não podem pedir músicas.
host-accepting-stop = Parar de aceitar pedidos
host-accepting-start = Voltar a aceitar pedidos
host-waiting = Esperando a vez
host-waiting-none = Nada esperando.
host-accept = Adicionar ao fim da fila
host-accept-next = Tocar em seguida
host-decline = Recusar
host-singers = Cantores
host-singers-none = Ninguém pediu música.
host-no-phone = sem celular
host-singer-counts = { $sung } cantadas, { $queued } na fila, { $waiting } esperando
host-reissue = Passar para outro celular
host-merge = Juntar com
host-remove = Remover
host-kept = A fila e os cantores abaixo são de uma noite anterior, guardados quando a máquina reiniciou. Nada toca até você escolher.
host-kept-continue = Continuar esta noite
host-reset = Começar uma nova noite
host-reset-hint = Isto limpa a fila, os pedidos e os cantores. A música atual continua tocando.
host-reset-confirm = Limpar tudo

## As músicas que este celular pediu

mine-heading = Suas músicas
mine-queue-heading = A fila completa
mine-withdraw = Cancelar esta música
request-waiting = Esperando a sua vez
request-queued = Na fila, lugar { $place }
request-accepted = Na fila
request-played = Começou
request-playing = Tocando agora
request-declined = Removida da fila
request-withdrawn = Cancelada
package-flag-uncurated = sem curadoria
package-flag-linked = vinculado
packages-shown = Pacotes na minha lista de músicas
packages-shown-hint = Pacotes desmarcados ficam ocultos na busca, nos artistas e nos filtros deste celular. Você ainda encontra as músicas deles pelo número ou nas favoritas.
packages-hidden-saved = Os pacotes desmarcados ficam ocultos na sua lista de músicas.
packages-all-shown = Todos os pacotes aparecem na sua lista de músicas.
empty-hidden-packages = Os pacotes ocultos em Configuração > Pacotes não entram na busca.
folder-needs-name = Digite um nome.
folder-made = Pasta { $folder } criada.
folder-renamed = Renomeada para { $folder }.
folder-deleted = Pasta apagada.
favorite-added = Adicionada a { $folder }.
favorite-removed = Removida de { $folder }.
favorite-removed-short = Removida.

## O que este aparelho diz de si mesmo

offline-not-answering = A máquina de karaokê não está respondendo.
offline-none-found = Nenhuma máquina de karaokê foi achada ainda.
offline-stream-closed = A máquina de karaokê encerrou a conexão.
connection-looking = Procurando uma máquina de karaokê…
connection-connecting = Conectando…
folder-name-taken = Já existe uma pasta com esse nome.
folder-only-one = Esta é a única pasta. Renomeie-a em vez de apagar.

share-error-format = Isso não é um código de favoritas.
share-error-damaged = Esse código está danificado. Leia ou copie de novo.
share-error-empty = Não há músicas nesta pasta para compartilhar.
share-error-too-large = Esta pasta é grande demais para um código só. Copie o texto em vez disso.

backup-error-not-ours = Esse não é um arquivo de favoritas.
backup-error-damaged = Não foi possível ler esse arquivo.
backup-error-empty = Não há músicas nesse arquivo.
backup-error-too-large = Esse arquivo é grande demais para ser um backup de favoritas.
backup-error-no-file = Nenhum arquivo foi escolhido.

step-back = Voltar
step-exit = Voltar para as favoritas

share-link = Compartilhar
backup-link = Backup
backup-setup-sub = Salvar suas favoritas em um arquivo, ou restaurar a partir de um

owner-page-link = Configurar esta máquina
owner-page-sub = Músicas, imagens, som e nome. Exige a senha da máquina

share-send = Enviar
share-send-sub = Mostrar um código para o outro aparelho ler
share-receive = Receber
share-title = Compartilhar { $folder }
share-receive-sub = Ler um código e adicionar as músicas dele em { $folder }
share-one-way =
    As músicas só são adicionadas, nunca removidas, e ler o mesmo código duas vezes não muda nada.
    Isto copia { $folder } em uma direção só. Para os dois aparelhos ficarem iguais, faça nos dois
    sentidos.

share-code-hint = No outro aparelho, abra a mesma pasta, escolha Receber e aponte a câmera para este código.
share-cant-scan = Não consegue ler?
share-code-copy = Copie este texto e cole em Receber no outro aparelho.
share-too-dense = Músicas demais para um código só. Copie o texto abaixo em vez disso.
share-code-alt = Código de { $folder }

share-camera-start = Ligar a câmera
share-camera-stop = Desligar a câmera
share-camera-starting = Ligando a câmera…
share-camera-got-it = Código lido…
share-camera-refused = A câmera não foi permitida. Permita o acesso à câmera para este app nas configurações do sistema, ou use “Não consegue ler?” abaixo.
share-camera-none = Nenhuma câmera foi encontrada. Use “Não consegue ler?” abaixo.
share-camera-failed = Não foi possível ligar a câmera. Use “Não consegue ler?” abaixo.
share-point-at = Aponte a câmera para o código no outro aparelho. As músicas dele serão adicionadas a { $folder }.
share-paste-hint = Cole o texto mostrado embaixo do código no outro aparelho.
share-continue = Continuar

share-confirm-add = Adicionar a { $folder }
share-confirm-mismatch = Este código veio de { $from }, e você está adicionando a { $into }.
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
        [0] { $count } músicas não estão em nenhum pacote deste aparelho: { $codes }.
        [one] Uma música não está em nenhum pacote deste aparelho: { $codes }.
       *[other] { $count } músicas não estão em nenhum pacote deste aparelho: { $codes }.
    }
count-folders =
    { $count ->
        [0] { $count } pastas
        [one] { $count } pasta
       *[other] { $count } pastas
    }
share-open-folder = Abrir { $folder }
share-return-leg =
    As músicas foram adicionadas a este aparelho. Para os dois aparelhos ficarem iguais, mostre o
    código desta pasta aqui e receba no outro aparelho.
share-show-code = Mostrar o código desta pasta

backup-title = Backup
backup-save = Salvar um backup
backup-save-sub = { $songs } em { $folders }, em um arquivo só
backup-nothing = Ainda não há favoritas aqui, então não há nada para salvar.
backup-restore = Restaurar de um arquivo
backup-restore-sub = Adicionar o conteúdo de um backup salvo às suas favoritas
backup-add-only =
    Restaurar só adiciona. As pastas que faltam são criadas, as músicas que já estão aqui são
    mantidas, e nada é removido. Restaurar o mesmo arquivo de novo não muda nada.
backup-restore-title = Restaurar favoritas
backup-choose-hint =
    Escolha um arquivo criado com Salvar um backup, deste aparelho ou do Arquivos, do Dropbox ou do
    Drive. O conteúdo dele é adicionado às suas favoritas. Nada é removido, e as pastas que faltam
    são criadas.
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
    Nada foi removido, e o arquivo não foi alterado. Restaurar de novo não adicionaria nada.
backup-open-favorites = Abrir favoritas

machine-now-using = Usando { $url } agora.
machine-copy-current =
    { $count ->
        [0] Já está atualizado ({ $count } músicas).
        [one] Já está atualizado ({ $count } música).
       *[other] Já está atualizado ({ $count } músicas).
    }
machine-copy-imported =
    { $count ->
        [0] { $count } músicas copiadas da máquina.
        [one] { $count } música copiada da máquina.
       *[other] { $count } músicas copiadas da máquina.
    }
machine-copy-not-answering = A máquina ainda não está respondendo. Ela será usada assim que responder.

# Uma versão nova, na aba Configuração do controle instalado.
updates-heading = Versões novas
updates-found = Saiu a versão { $version }.
updates-download = Baixar { $name }
updates-release-page = Notas da versão e downloads
updates-skip = Pular esta versão
updates-checking = Verificando agora…
updates-failed = Não foi possível acessar a página de versões. Verifique a rede e tente de novo.
updates-current = Esta é a versão mais nova, { $version }.
updates-checked-on = Última verificação em { $date }.
updates-check-now = Verificar agora
updates-automatic = Verificar uma vez por dia
updates-declined = A verificação automática está desligada nesta sessão, mesmo com a caixa acima marcada. Você ainda pode usar Verificar agora.

# Só os aplicativos nativos usam estas mensagens.
native-copy-asking = Verificando a lista de músicas…
native-copy-songs = Copiando as músicas: { $copied }
native-copy-songs-of = Copiando as músicas: { $copied } de { $of }
native-network-denied = Este aplicativo não tem permissão para usar a rede local.
native-network-denied-hint = Sem essa permissão, ele não consegue achar nem acessar a máquina de karaokê. Ative Rede Local para este aplicativo nos ajustes do sistema.
native-open-settings = Abrir os Ajustes
# Os nomes do Android para a mesma permissão e o mesmo lugar.
native-nearby-denied-hint = Sem essa permissão, ele não consegue achar nem acessar a máquina de karaokê. Permita Dispositivos por perto para este aplicativo nas configurações do sistema.
native-nearby-open-settings = Abrir as configurações
native-try-again = Tentar de novo
native-lost-hint = A fila e os controles voltam sozinhos. Você ainda pode procurar músicas.
native-find-song = Procurar uma música
native-demo-busy = Uma música de demonstração só pode começar quando nada está tocando e a fila está vazia.
native-transport-hide = Ocultar controles
native-several-found = Foi encontrada mais de uma máquina de karaokê. Escolha a sua.
native-cancel = Cancelar
native-close = Fechar
native-code-forget = Esquecer o código
native-language-device = Igual ao aparelho
native-player-show = Mostrar o player
native-singer-moved = Digite “{ $name }” no outro celular. Ele assume as músicas deste cantor.
native-singer-remove = Remover { $name } e as músicas deste cantor?
native-copy-code = Copiar
native-code-copied = Copiado
native-backup-send = Enviar um backup
native-backup-send-sub = Compartilhar o mesmo arquivo com outro aplicativo ou aparelho
native-backup-saved = O backup foi salvo.
native-menu-player = Player
native-back = Voltar
native-key-reset = Redefinir tom
native-tempo-reset = Redefinir ritmo
native-volume-up = Aumentar volume da música
native-volume-down = Diminuir volume da música
native-backup-saved-as = { $file } foi salvo.
native-access-level = Este aparelho pode:
native-singer-add = Adicionar outro cantor
native-camera-hold = Mostre o código do outro aparelho à câmera deste Mac. As músicas dele serão adicionadas a { $folder }.
native-licenses-about = As licenças do KaraokeMachine e das bibliotecas que estão neste aplicativo.

# The licenses of the application, and of the libraries, fonts and sounds in it.
licenses-link = Licenças
licenses-about = As licenças do KaraokeMachine e das bibliotecas, fontes e sons que ele contém. Toque em um nome para ler a licença.

privacy-link = Política de privacidade
privacy-url = https://rrgmc.github.io/karaokemachine/docs/privacy-pt-BR.html
