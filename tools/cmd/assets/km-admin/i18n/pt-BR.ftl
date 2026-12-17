# As páginas do próprio KaraokeMachine Admin, em português do Brasil.
#
# **Linguagem simples**, que é a regra com que este arquivo começa porque todo catálogo do projeto
# começa assim: `What a user reads is written in plain application language`. Quem lê aqui é a pessoa
# que está preparando uma máquina em um computador, então o registro é o de quem opera — mais simples
# que o controle do cantor e não mais técnico do que a tarefa exige.
#
# **Só a metade deste programa.** *Esta máquina*, Músicas, Imagens e Som são marcação do
# `km-admin-pages` e vêm do catálogo daquele crate. O que está aqui é a porta de entrada, a busca de
# imagens e a busca de bancos — a metade que `A fourth program, rather than a fourth tab on the
# owner's page` mantém fora da máquina.
#
# **Os dados ficam como chegam.** A nota *como ele soa* de um banco e sua licença vêm do `km-banks`;
# os termos de um provedor e o crédito de uma fotografia vêm do provedor. São valores, como o título
# de uma música no controle, e traduzi-los não é tarefa deste arquivo.

## A porta de entrada --------------------------------------------------------

door-heading = Qual máquina?
door-password = Senha da máquina
door-explained = Este programa envia tudo para a máquina que você escolher aqui. A máquina precisa estar ligada para conferir a senha.
door-chosen-unnamed = A última máquina escolhida
door-last-used = usada por último
door-another = Usar outro endereço
door-typed = Usar este endereço
door-address = Endereço da máquina
door-address-example = 192.168.1.50
door-library-address = Para uma biblioteca de músicas, inclua a porta: 192.168.1.50:8183.
door-looking = Procurando máquinas nesta rede…
door-none-found = Nenhuma máquina ou biblioteca de músicas foi encontrada. Ligue a máquina e procure de novo, ou digite um endereço.
door-look-again = Procurar de novo
door-this-one = selecionada
door-badge-saved = senha salva
door-badge-library = biblioteca de músicas
door-badge-logged-in = conectado
door-use = Conectar
door-other-password = Digitar outra senha
door-password-heading = Digite a senha desta máquina
door-log-in = Entrar
door-back = Escolher outra máquina
door-saved-for = A senha de { $machine } está salva neste computador.
door-saved-here = A senha desta máquina está salva neste computador.
door-remember = Lembrar esta senha neste computador
door-remember-open = A senha fica salva em um arquivo protegido apenas pela sua conta de usuário neste computador.
door-forget = Esquecer senha
door-where = A menos que alguém a tenha alterado, a senha é o código de seis dígitos mostrado na tela da máquina.

door-locale-heading = Idioma do programa
door-locale-save = Salvar
door-locale-note = O idioma destas páginas. Para mudar o idioma da tela da máquina, use Idioma da tela.
door-locale-changed = Estas páginas agora estão neste idioma.
door-needs-an-address = Digite um endereço ou escolha uma máquina.
door-no-machine = Não foi possível usar esse endereço.
door-password-refused = Senha incorreta.
door-saved-refused = A senha salva neste computador não foi aceita. Digite a senha atual da máquina.
door-needs-a-password = Digite a senha desta máquina para usá-la com este programa.
door-unreachable = Essa máquina não respondeu. Verifique se ela está ligada e se o endereço está correto.
send-needs-password = Esta máquina exige a senha antes que você possa enviar algo para ela. Digite a senha aqui e envie de novo.
send-needs-machine = Escolha uma máquina antes de enviar.
bank-unknown = Esse banco não está na lista.
bank-not-here = Esse banco não está na pasta deste programa.
bank-remove-failed = Não foi possível remover { $bank }: { $why }
pack-unknown = Esse pacote não está na pasta deste programa.
pack-remove-failed = Não foi possível remover { $pack }: { $why }
keys-not-remembered = Não foi possível salvar a chave: { $why }
keys-not-forgotten = Não foi possível apagar as chaves: { $why }
job-busy-search = Uma busca já está em andamento.
job-busy-fetch = Um download já está em andamento.
search-needs-terms = Digite pelo menos um termo de busca.
search-needs-key = { $provider } exige uma chave de API sua.

## O que uma tarefa está fazendo ---------------------------------------------

phase-starting = começando
phase-searching = procurando
phase-downloading = baixando
phase-measuring = medindo
phase-building = montando
phase-sending = enviando

job-stopping = parando
job-stop = Parar

## A tabela de bancos --------------------------------------------------------

sound-heading = Som
sound-lead = Um banco de som é o conjunto de instrumentos usado para tocar as músicas MIDI. Baixe um e envie para a máquina.
sound-note = As observações sobre cada banco vêm de ouvi-lo, e cada licença é a informada nos arquivos do banco. Os downloads vêm diretamente de cada editor.

banks-no-answer = A máquina não respondeu, então esta lista não pode mostrar quais bancos ela já tem. Você ainda pode baixar bancos; eles ficam salvos neste computador.

column-bank = Banco
column-size = Tamanho
column-what-its-like = Como ele soa
column-license = Licença

bank-recommended = Recomendado
bank-shortlist = seleção
bank-here = neste computador
bank-on-the-machine = na máquina
bank-by-hand-from-site = baixe no site do banco
bank-by-hand-only = só download manual
bank-too-large = grande demais para enviar, mas a máquina pode baixá-lo sozinha

action-get = Baixar
action-send = Enviar
action-send-again = Enviar de novo
action-remove = Remover

bank-remove-confirm = Remover { $bank } da pasta deste programa? Uma cópia que já esteja na máquina não é removida.

## Pacotes neste computador --------------------------------------------------

packs-heading = Pacotes neste computador
packs-empty = Nenhum pacote ainda. Cada busca concluída salva um pacote aqui, e ele fica até você removê-lo.
packs-note = Um pacote é um arquivo zip que você pode enviar para quantas máquinas quiser. Removê-lo aqui não o remove das máquinas para as quais você já o enviou.

column-pack = Pacote
column-pictures = Imagens
column-built = Criado

pack-remove-confirm = Remover { $pack } da pasta deste programa? As máquinas para as quais você já o enviou mantêm a cópia delas.

## Procurando imagens --------------------------------------------------------

pictures-heading = Imagens
pictures-lead = Encontre imagens de fundo que deixam as letras fáceis de ler, e envie-as para a máquina.

providers-heading = Fonte das imagens
provider-no-account = não precisa de conta
provider-key-set = chave de API definida
provider-needs-key = precisa da sua chave de API
provider-get-key = Obtenha uma chave de API em

key-field = Chave de API da fonte selecionada
key-placeholder = deixe em branco para manter a chave atual
key-remember = Lembrar a chave neste computador
key-remember-unix = Salva na pasta deste programa, onde só você pode lê-la.
key-remember-windows-lead = Salva na pasta deste programa.
key-remember-windows-warning = O Windows não permite que este programa restrinja o arquivo só à sua conta, então ele fica protegido apenas pelas permissões da sua pasta de perfil de usuário.

pack-name-field = Nome do pacote
pack-name-hint = A máquina também mostra este nome. Use letras minúsculas, dígitos e traços.
pack-name-needed = Digite um nome para o pacote antes de procurar. Ele faz parte do nome do arquivo, para você poder diferenciar os pacotes.

terms-field = Termos de busca, um por linha
pages-field = Páginas por termo
count-field = Imagens no pacote
contrast-field = Contraste mínimo
contrast-hint = 7,0 é o nível WCAG AAA, que o pacote embutido da máquina usa.
ask-width-field = Largura mínima a pedir (px)
ask-width-hint = Enviada à fonte das imagens, que filtra pela largura que ela informa para cada foto. O arquivo baixado pode ser menor.
keep-width-field = Largura mínima a manter (px)
keep-width-hint = A largura real que o arquivo baixado precisa ter. Reduza se todas as imagens forem rejeitadas como too_small_on_disk.

action-save = Salvar
action-forget-keys = Esquecer todas as chaves salvas

search-heading = Procurar
search-note = Só a etapa de busca baixa imagens. Depois de mudar as opções, você pode rodar de novo sem baixá-las outra vez.
search-kept = O pacote pronto fica salvo neste computador. Envie-o para uma máquina pela lista abaixo.
action-search = Procurar, medir e montar

review-heading = Resultados
review-verdict = { $chosen } de { $looked_at } { $looked_at ->
        [0] imagens passaram
        [one] imagem passou
       *[other] imagens passaram
    } pelas verificações.
review-may-pass-on = este pacote pode ser compartilhado
review-for-this-machine = só para uso próprio, não compartilhe
review-rejected = Rejeitadas:

picture-alt = um papel de parede candidato, de { $author }
picture-contrast = contraste
