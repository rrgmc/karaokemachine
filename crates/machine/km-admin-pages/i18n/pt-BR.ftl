# O que as páginas de `/admin/` dizem.
#
# Tradução de `en.ftl`, que é onde toda mensagem é escrita primeiro.
#
# **Um leitor diferente do cantor.** Aqui é quem instalou a máquina, sentado na frente dela de
# propósito — então uma frase pode explicar uma consequência, o que um aviso num celular não pode.

## As páginas

admin-title = Configurando a máquina de karaokê
tab-machine = Esta máquina
tab-songs = Músicas
tab-sound = Som
tab-pictures = Imagens

## Os painéis de Esta máquina

pane-general = Geral
pane-access = Acesso
pane-singers = Cantores e fila
pane-playback = Reprodução
pane-developer = Desenvolvedor
pane-singers-none = Esta máquina não tem ajustes de cantores.

## Entrar

sign-in = Entrar
password-field = A senha
password-placeholder = pelo menos 4 caracteres

## Este programa entrando na máquina

login-yes = Este programa está conectado.
login-no = Este programa não está conectado, então nada aqui pode ser alterado ainda.
login-needed = Esta máquina pede a senha antes que algo possa mudar. Digite-a aqui.
login-forgotten = Este computador esqueceu essa senha.

## A máquina

machine-name = Nome da máquina
machine-where = Endereço
machine-unreachable = Máquina não está acessível na rede.
machine-open-hint = { $addresses ->
    [0] Abra um destes num celular para procurar e escolher músicas.
    [one] Abra este endereço num celular para procurar e escolher músicas.
   *[other] Abra um destes num celular para procurar e escolher músicas.
 }
password-change = Trocar
password-change-warning = Trocá-la desconecta todos os navegadores, inclusive este.

## Músicas

songs-add = Adicionar músicas
songs-empty = Nenhuma música ainda. Adicione um pacote acima.
column-package = Pacote
column-songs = Músicas
column-numbers = Números
column-bank = Faixa
column-move = Mover
package-bank = Banco do pacote { $package }
package-remove = Remover { $package }

## Som

bank-add = Adicionar um banco de sons
bank-add-hint = Um SoundFont decide como os instrumentos soam. Um arquivo .sf2, até 1 GB.
banks-here = Bancos nesta máquina
bank-use = Usar este
bank-bundled = veio com a máquina
bank-playing = tocando
bank-remove = Remover { $bank }
column-file = Arquivo
column-size = Tamanho
package-flag-uncurated = sem curadoria
package-flag-linked = vinculado
package-reads-from = Toca de { $folder }
package-reads-from-all = Toca de qualquer lugar da pasta vinculada
column-version = Versão
output-heading = Por onde o som sai
output-hint = A máquina guarda esta escolha.
output-system = Seguir o sistema
output-choose = Escolha a saída
output-save = Usar esta saída
output-playing = Tocando por { $device }.
output-is-system = é o que o sistema aponta agora
output-absent = não está conectada
output-changed = Agora o som sai por { $device }.
output-changed-system = Agora o som segue a saída padrão do sistema.
output-fell-back = A saída escolhida não está presente, então “{ $device }” está tocando no lugar dela.
output-show-all = Mostrar todos os nomes destas saídas
output-show-fewer = Mostrar uma linha por saída
output-busy = Não é possível trocar a saída com uma música tocando ou na fila. Pare a música primeiro.
output-none = Esta máquina não informou nenhuma saída.
level-heading = Com que força a máquina envia o som
level-hint = Ajuste uma vez e use o volume do próprio amplificador. Enviar no máximo costuma ser o certo.
level-now = Enviando a { $db } dB.
level-decibels = { $db } dB
level-save = Usar este nível
level-change = Mudar o nível
level-hide = Deixar o nível como está
level-changed = Agora a máquina envia a { $db } dB.
level-deeper = O controle desce mais do que o cursor mostra.
level-none = Esta saída não tem nível que a máquina possa ajustar. O volume fica no aparelho ligado a ela.
level-unreadable = Não foi possível ler esse nível.
level-confirm-from = Agora
level-confirm-to = Depois
confirm-level-heading = Aumentar a máquina?
confirm-level = Este é o nível que entra no amplificador, e tudo ficará mais alto na mesma medida. Abaixe o amplificador antes se a sala já estiver ajustada.
confirm-level-button = Aumentar
lyric-offset-heading = Quando a letra acende
lyric-offset-hint = Adiante a letra quando ela acende depois da música nesta televisão. A máquina guarda esta escolha.
lyric-offset-none = A letra acende junto com a música.
lyric-offset-early = A letra acende { $ms } ms antes da música.
lyric-offset-late = A letra acende { $ms } ms depois da música.
lyric-offset-save = Usar este tempo
lyric-offset-unreadable = Não foi possível ler esse tempo.

## Imagens

picture-add = Adicionar um conjunto
picture-next = Próxima
picture-changes-every = Muda a cada
picture-interval = { $seconds ->
    [0] { $seconds } segundos
    [one] { $seconds } segundo
   *[other] { $seconds } segundos
 }
picture-interval-and-song = { $interval }, e quando uma música começa
picture-in-folder = Na pasta
picture-remove = Remover { $picture }

## Ações

action-add = Adicionar
upload-sending = Enviando. Deixe esta página aberta até terminar.
action-remove = Remover
action-rename = Renomear
action-cancel = Cancelar
action-on-screen = Na tela
action-on-machine = Nesta máquina

## Idioma

locale-machine = Idioma da tela

machine-elsewhere = Outra máquina

pictures-find-heading = Procurar algumas
pictures-find-hint = Procure fotografias, confira se as palavras vão ficar legíveis sobre elas, e monte um conjunto para enviar.
pictures-find-link = Procurar imagens
banks-fetch-heading = Baixar um
banks-fetch-hint = Baixe um banco de sons e envie, para uma máquina sem internet própria.
banks-fetch-link = Baixar um banco de sons
locale-save = Salvar
locale-changed = A tela agora está neste idioma.
no-such-locale = Esta versão não tem esse idioma.

## Modo demonstração

demo-heading = Modo demonstração
demo-hint = Toca músicas sozinha quando ninguém está cantando.
demo-enabled = Modo demonstração
demo-persist = Manter depois de reiniciar
demo-save = Salvar
demo-on-run = Modo demonstração habilitado até reiniciar.
demo-on-stored = Modo demonstração habilitado, inclusive depois de reiniciar.
demo-off-run = Modo demonstração desabilitado até reiniciar.
demo-off-stored = Modo demonstração desabilitado, inclusive depois de reiniciar.
demo-delay-label = Começar depois de tantos segundos de silêncio
demo-delay-save = Salvar
demo-delay-saved = A máquina vai esperar { $seconds } segundos. Guardado para sempre, como toda espera.
demo-delay-bad = Isso não é um número de segundos.

## O fim de uma música

end-on-silence-hint = Alguns arquivos continuam em silêncio depois que a música para.
end-on-silence-enabled = Encerrar a música quando o resto é silêncio
end-on-silence-on = A máquina encerra a música quando o resto dela é silêncio.
end-on-silence-off = A máquina toca cada música até o fim do arquivo.

## Tom e ritmo das músicas gravadas

adjust-recordings-hint = Vídeos, MP3+G e áudio gravado. Desligue se engasgarem.
adjust-recordings-enabled = Tom e andamento em músicas gravadas
adjust-recordings-on = As músicas gravadas mudam de tom e de ritmo, a partir da próxima música.
adjust-recordings-off = As músicas gravadas tocam no próprio tom e ritmo, a partir da próxima música.

## O anúncio

announcement-heading = Anúncio
announcement-hint = Mostra o título e o cantor antes de uma música da fila começar.
announcement-enabled = Anunciar cada música
announcement-length-label = Segundos na tela
announcement-save = Salvar
announcement-on = Cada música da fila é anunciada por { $seconds } segundos.
announcement-off = As músicas da fila começam sem anúncio.
announcement-length-bad = Isso não é um número de segundos.

window-menu-heading = Menu na tela
window-menu-hint = Um botão Menu aparece quando o mouse passa sobre a janela.
window-menu-on = A janela mostra o Menu quando o mouse se move.
window-menu-off = A janela não mostra o Menu.

display-panels-heading = Painéis na tela
display-panels-hint = Busca, fila e reprodução na tela da própria máquina. Desligue onde os convidados alcançam a tela.
display-panels-on = A tela mostra os painéis interativos.
display-panels-off = Os painéis interativos na tela estão desligados.

updates-heading = Versões novas
updates-hint = Lê um arquivo pequeno da página de versões. Não instala nada.
updates-found = Saiu a versão { $version }.
updates-download = Baixar { $name }
updates-release-page = O que há de novo, e todos os downloads
updates-skip = Pular esta versão
updates-checking = Verificando agora. Recarregue daqui a pouco.
updates-failed = Não foi possível acessar a página de versões. Verifique a rede e tente de novo.
updates-current = Esta é a versão mais nova.
updates-checked-on = Última verificação em { $date }.
updates-check-now = Verificar agora
updates-automatic = Verificar uma vez por dia
updates-declined = Esta execução não verifica sozinha. Verificar agora continua funcionando.
updates-check-started = Procurando uma versão mais nova. Recarregue daqui a pouco.
updates-automatic-on = A máquina verifica uma vez por dia se há uma versão nova.
updates-automatic-off = A máquina só verifica quando você aperta Verificar agora.
updates-skipped = A versão { $version } não será mais oferecida. Uma mais nova será.

## Desligar

power-heading = Energia
power-restart = Reiniciar o aplicativo
power-restart-hint = Aplica as configurações que esperam uma reinicialização.
power-shutdown = Desligar a máquina
power-shutdown-hint = Faça isto antes de tirar da tomada.

confirm-shutdown-heading = Desligar esta máquina?
confirm-shutdown = A máquina desliga. Alguém precisa apertar o botão de força dela para ligar de novo.
confirm-shutdown-button = Desligar

farewell-restart-heading = Reiniciando
farewell-restart = A máquina está iniciando de novo. Esta página volta sozinha em alguns segundos.
farewell-shutdown-heading = Desligando
farewell-shutdown = A máquina está desligando. Aperte o botão de força dela quando quiser de volta.

## Confirmar uma remoção

confirm-remove-heading = Remover “{ $name }”?
confirm-remove-button = Remover
confirm-remove-package = { $songs ->
    [0] Suas { $songs } músicas saem
    [one] Uma música sai
   *[other] Suas { $songs } músicas saem
 } desta máquina, e o arquivo do pacote é apagado.
confirm-remove-bank = O arquivo do banco é apagado desta máquina.
confirm-remove-bank-playing = Este é o banco que a máquina está tocando. Ela vai voltar para o banco padrão.
confirm-remove-picture = O arquivo da imagem é apagado desta máquina.

## O que uma página diz quando não acha o que a URL nomeou

no-such-package = Não existe pacote com esse nome.
no-such-bank = Não existe banco com esse nome.
no-such-picture = Não existe imagem com esse nome.
confirm-remove-picture-last = Esta é a última imagem sua. A máquina vai voltar a exibir as imagens padrão.
pictures-in-it = Imagens dentro

## O texto corrido das páginas

password-new = Nova senha
machine-name-hint = Celulares e ferramentas mostram este nome.
pictures-bundled-hint = Estas são as imagens que vieram com a máquina. Ao adicionar uma, as imagens padrão não serão mais exibidas.
picture-kinds-hint = Um zip de imagens. JPEG, PNG e WebP dentro dele.
picture-showing-nothing = nenhuma ainda
songs-add-hint = Um pacote é um arquivo só, com as músicas, os números, os títulos e os artistas dentro. Crie um com o Package Builder e mande para cá.
songs-count = { $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
 } em { $packages ->
    [0] { $packages } pacotes
    [one] { $packages } pacote
   *[other] { $packages } pacotes
 }.
page-title = { $machine } — configuração

## A aba Problemas

tab-problems = Problemas
problems-refused-heading = Pacotes que não carregaram
problems-refused-hint = Estes arquivos de pacote estão nesta máquina, mas as músicas deles não puderam ser carregadas.
problems-refused-empty = Todos os pacotes carregaram.
problems-other-heading = Todo o resto
problems-other-empty = O som e as imagens estão funcionando.
column-what-is-wrong = O que está errado
problems-delete = Apagar o arquivo
problems-delete-label = Apagar { $file }
problems-go-there = Mais sobre isto na aba dele
problems-choose-bank = Escolha um banco de sons
confirm-delete-heading = Apagar “{ $file }”?
confirm-delete-button = Apagar o arquivo
problems-nothing-refusing = Esta falha não ocorre mais. Foi corrigida, ou o arquivo não existe mais.
problems-file-gone = O arquivo foi apagado.

## De onde vêm as imagens na tela

pictures-from-owner = Suas próprias imagens.
pictures-from-overlay = Imagens da pasta local.
pictures-from-bundled = As imagens padrão.
column-folder = Pasta
confirm-delete-problem = O arquivo é apagado desta máquina.
confirm-delete-problem-rebuild = Se você puder gerar este pacote de novo, refazê-lo e enviá-lo resolve o problema, em vez de apenas remover o arquivo.
pictures-from-setting = As imagens vêm da pasta definida por wallpaper.dir em settings.json, que tem prioridade. Imagens adicionadas aqui só aparecem depois que essa configuração for removida.
factory-password-banner = Esta máquina ainda usa a senha padrão.
factory-password-change = Mudar
factory-password-explained = A máquina criou este PIN na primeira vez que ligou, e o mostra na tela até você mudá-lo.
password-reset = Voltar a um PIN novo
sessions-heading = Aparelhos conectados
sessions-explained = Desconecta todos os celulares e navegadores, inclusive este. A senha continua a mesma.
sessions-reset = Sair em todos os aparelhos
access-heading = Quem pode fazer o quê
access-explained = O que um celular sem código pode fazer. A senha abre tudo.
access-room = Sem código
access-view = Só assistir
access-request = Pedir músicas
access-queue = Pedir, pôr fora da vez, mudar tom e andamento
access-control = Tudo isso, pular e tocar agora
singers-heading = Cantores
singers-queue-order = Ordem da fila
singers-order-arrival = Na ordem dos pedidos
singers-order-turns = Os cantores se revezam
singers-name-required = Todo cantor informa um nome
singers-max-per-device = Cantores em um celular
singers-max-waiting = Músicas em espera por cantor
singers-save = Salvar
singers-saved = A máquina agora pede isso de todo cantor.
keep-evening-heading = Depois de reiniciar
keep-evening-hint = Para uma queda de energia não encerrar a noite. Nada toca até alguém apertar tocar.
keep-evening-enabled = Manter a fila e os cantores
keep-evening-on = A máquina guarda a noite quando reinicia.
keep-evening-off = A máquina inicia sempre com a fila vazia.
linked-packages-heading = Pacotes vinculados
linked-packages-hint = Um pacote vinculado não contém músicas. Ele toca arquivos de música de uma pasta desta máquina. Ligue isto só para pacotes que você montou, ou de alguém em quem você confia.
linked-packages-folder = Pasta dos pacotes vinculados
linked-packages-folder-hint = O caminho completo da pasta na máquina, por exemplo /tunes/karaoke ou D:\tunes\karaoke. Deixe em branco para não definir pasta.
linked-packages-folder-save = Salvar a pasta
linked-packages-folder-saved = A máquina toca pacotes vinculados dessa pasta.
linked-packages-folder-saved-missing = Salvo. Essa pasta não existe, então a máquina não aceita pacotes vinculados até ela existir.
linked-packages-folder-cleared = Nenhuma pasta está definida. A máquina não aceita pacotes vinculados.
linked-packages-folder-unset = Nenhuma pasta está definida, então a máquina ainda não aceita pacotes vinculados.
linked-packages-folder-missing = A pasta definida não existe, então a máquina ainda não aceita pacotes vinculados.
linked-packages-enabled = Aceitar pacotes vinculados
linked-packages-on = A máquina aceita pacotes vinculados.
linked-packages-on-no-folder = Salvo. A máquina não aceita pacotes vinculados até uma pasta ser definida.
linked-packages-on-folder-missing = Salvo. A máquina não aceita pacotes vinculados até a pasta definida existir.
linked-packages-off = A máquina não aceita pacotes vinculados. As músicas dos que ela tinha são removidas quando nada está tocando.
singers-number-bad = Digite um número inteiro, ou deixe a primeira caixa vazia.
access-queue-code = Código para pôr fora da vez
access-control-code = Código para também pular e tocar agora
access-host-code = Código para a aba do anfitrião
access-code-set = definido
access-code-unset = não definido
access-code-clear = Apagar
access-save = Salvar
debug-heading = Depuração
debug-explained = Toca arquivos direto do disco da máquina. Vale a partir da próxima reinicialização.
switch-after-restart = Vale a partir da próxima reinicialização.
console-heading = Console de desenvolvimento
console-explained = Uma página em /dev/ que não pede senha enquanto está ligada. Precisa da depuração também. Vale a partir da próxima reinicialização.
console-needs-debugging = O console está ligado, mas a depuração está desligada. Precisa dos dois.
performance-heading = Estatísticas de quadros
performance-explained = Desenha as estatísticas de quadros sobre a imagem, como a tecla F12.
songs-uncounted = não foi possível contar

error-offline = Esta máquina não está respondendo.
error-unauthorized = Esta máquina pede uma senha.
error-not-found = Não encontrado.

tab-library = Biblioteca
action-in-library = Nesta biblioteca
library-what = O que é esta biblioteca
library-name = Nome da biblioteca
library-packages = Pacotes
library-wallpaper-packs = Pacotes de papéis de parede
library-unreadable = Não foi possível ler os dados da biblioteca.
library-no-address = A biblioteca ainda não está acessível na rede.
library-address-hint = As máquinas desta rede encontram a biblioteca sozinhas. Onde uma máquina ou uma ferramenta pedir um endereço, digite um destes.
library-pin = PIN de administração
library-pin-hint = A biblioteca gerou este PIN na primeira vez que iniciou. Ele é a senha para instalar e remover até você definir a sua, e a biblioteca o mostra no console e no log a cada início até lá.
library-password-warning = Trocá-la desconecta todos os navegadores e ferramentas, inclusive este. As máquinas que leem músicas da biblioteca não são afetadas.
library-name-hint = As máquinas mostram este nome quando oferecem a biblioteca. Até 63 caracteres.
autostart-heading = Iniciar quando eu entrar
autostart-hint = No computador onde esta biblioteca roda, ela inicia como um ícone na barra, sem janela, quando você entra na sua conta. Assim as máquinas a encontram na noite em que precisam dela.
autostart-enabled = Iniciar a biblioteca quando eu entrar
autostart-on = A biblioteca inicia quando você entra.
autostart-off = A biblioteca não inicia mais quando você entra.
autostart-needs-approval = Permita o KaraokeMachine Library nos Ajustes do Sistema, em Geral, Itens de Início. Ela passa a iniciar quando você entrar.
read-password-heading = Quem pode ler
read-password-is-open = A leitura está aberta: qualquer máquina ou ferramenta da rede pode ler as músicas e as imagens desta biblioteca.
read-password-is-set = A leitura pede senha: máquinas e ferramentas entram com ela antes de ler.
read-password-hint = Instalar e remover sempre pedem a senha da biblioteca, acima, seja qual for a escolha aqui. Uma máquina pede a senha de leitura quando o dono escolhe esta biblioteca.
read-password-save = Definir a senha de leitura
read-password-clear = Abrir a leitura de novo
read-password-set = A leitura agora pede a senha.
read-password-cleared = A leitura está aberta de novo.
read-password-too-short = Uma senha precisa de pelo menos { $min } caracteres.
source-heading = De onde vêm as músicas
source-now = Agora
source-next = A partir do próximo início
source-library = A biblioteca de músicas
source-local = As músicas desta máquina
source-address = Endereço
source-pending = A mudança vale quando a máquina iniciar de novo. Até lá ela mantém as músicas e a fila que tem. Cada origem guarda a própria fila para quando voltar.
source-choose = Escolher uma biblioteca de músicas
source-use-local = Usar as músicas desta máquina
source-page-hint = Uma biblioteca de músicas guarda os pacotes da casa em um computador, e toda máquina que a usa mostra as mesmas músicas com os mesmos números. Os pacotes, o catálogo e os bancos desta máquina continuam como estão, e voltar a eles traz de volta exatamente o que ela tinha.
source-password-heading = Esta biblioteca pede a senha de leitura
source-password-hint = A máquina entra uma vez e guarda só o que a biblioteca devolve. A senha em si não fica guardada em lugar nenhum.
source-password = Senha de leitura
source-sign-in = Entrar e usar esta biblioteca
source-found = Encontradas na rede
source-found-none = Nenhuma biblioteca de músicas respondeu na rede. Digite o endereço dela abaixo.
source-found-off = Esta máquina não procura na rede. Digite o endereço da biblioteca abaixo.
source-in-use = em uso
source-use = Usar esta biblioteca
source-address-heading = Pelo endereço
source-address-hint = A janela da biblioteca mostra os endereços dela. Um endereço sem porta usa a porta da própria biblioteca.
source-back = Voltar para Músicas
source-blank-address = Digite o endereço da biblioteca.
source-chosen = A partir do próximo início, esta máquina pega as músicas de { $name }.
source-unreachable = Nada respondeu em { $address }.
source-not-a-library = Algo respondeu em { $address }, e não é uma biblioteca de músicas.
source-not-the-one = Outra biblioteca responde em { $address } agora. Procure de novo, ou digite o endereço dela.
source-needs-password = { $name } pede a senha de leitura.
source-wrong-password = { $name } não aceitou essa senha.
source-failed = Não foi possível usar a biblioteca: { $why }
source-local-chosen = A partir do próximo início, esta máquina volta a pegar as músicas das próprias pastas.
factory-password-banner-library = Esta biblioteca ainda usa o PIN que gerou.
action-close = Fechar
group-screen = Tela
group-songs = Durante a música
singers-max-per-device-hint = Vazio para não limitar.
singers-max-waiting-hint = Quando os cantores se revezam.
action-from-library = Da biblioteca de músicas
songs-from-library-hint = Estes vêm de uma biblioteca de músicas. Adicione, mova e remova lá.
