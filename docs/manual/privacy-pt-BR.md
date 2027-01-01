# Política de privacidade

[English](privacy.md) | **Português (Brasil)**

Esta política vale para todos os programas do KaraokeMachine, inclusive os aplicativos KaraokeMachine
e KaraokeMachine Remote para Android e iOS. Os programas não têm contas nem anúncios, e o
desenvolvedor não recebe nenhum dado deles.

## Quando um programa se conecta à internet

**Nenhum dos programas envia telemetria, relatórios de falha ou dados de uso, e nenhum instala
atualizações.** Um relatório de falha é salvo em um arquivo no próprio aparelho. Um programa se
conecta à internet só nos casos listados abaixo.

- **A máquina e o controle remoto procuram uma versão mais nova** uma vez por dia, lendo um arquivo
  pequeno da página de downloads. O pedido contém só o nome e a versão do programa. Você pode
  desligar isso em **Verificar uma vez por dia**, e **Verificar agora** continua funcionando. **Um
  aplicativo instalado pelo Google Play nunca faz essa verificação**, porque o Google Play o
  atualiza.
- **O instalador do Windows** baixa o instalador do WebView2, da Microsoft, se você escolher uma
  ferramenta que precisa dele e o computador não o tiver.
- **A máquina baixa um banco de sons**, um arquivo com os sons dos instrumentos, quando você pede.
  Ela também baixa um na primeira vez que inicia, se você deixou essa opção marcada no instalador.
  **No Android, no Meta Quest, no iOS e em uma TV Samsung**, o aplicativo pergunta uma vez se deve
  baixar o banco de sons recomendado, de cerca de 240 MB, e mostra o nome, o tamanho e a licença do
  banco. Ele só baixa o banco se você concordar. Você também pode baixar depois, na aba **Som**. Os
  bancos de sons vêm de servidores públicos de arquivos: GitHub, Hugging Face,
  Internet Archive e Oregon State University Open Source Lab.
- **O KM Admin baixa um banco de sons** quando você clica em **Baixar**.
- **O KM Admin e o `km-wallpaper-pack` pesquisam no Openverse, no Pixabay ou no Pexels** quando você
  procura imagens. As palavras da pesquisa são enviadas a esse serviço, junto com a chave de API que
  você informou, se houver. Depois as imagens são baixadas dos endereços que o serviço devolve.

Um download envia um pedido simples, sem nada que identifique você. Como em qualquer conexão, o
servidor vê o seu endereço de internet, e vale a política de privacidade do dono dele. Um link do
*YouTube* em um controle remoto ou no criador de pacotes abre o YouTube no seu navegador ou no
aplicativo do YouTube, com o título e o artista da música como pesquisa, e só quando você clica nele.

## Na sua rede local

**A máquina oferece as páginas do controle remoto e a API HTTP à sua rede local**, e anuncia ali o
seu nome e endereço por mDNS, a forma padrão de os aparelhos se encontrarem. Os controles remotos e
as ferramentas se conectam diretamente a ela. Qualquer aparelho na mesma rede pode ver as músicas e a
fila, inclusive os nomes dos cantores.

**O KaraokeMachine Remote envia o que você faz para a máquina que você usa com ele**: pedidos de
músicas, comandos de reprodução, nomes de cantores, os códigos que você digita e um número aleatório
que permite à máquina contar os cantores de um aparelho. Ele não envia isso a nenhum outro aparelho.
No Windows e no Linux, o controle remoto desenha as páginas com um servidor web próprio. Esse servidor
só aceita conexões do computador em que ele roda, a menos que você inicie o programa com a opção
`--lan`.

**O seu sistema pode perguntar se o controle remoto pode usar a sua rede local.** No iPhone, no iPad e
no Mac, essa permissão se chama *Rede Local*. No Android 17, ela se chama *Dispositivos por perto*. O
controle remoto a usa só para encontrar e controlar a máquina.

## O que fica salvo no seu aparelho

- **A máquina** salva as configurações e os pacotes de músicas, as imagens e os bancos de sons que
  você adiciona.
- **O KaraokeMachine Remote** salva o endereço da máquina, uma cópia da lista de músicas dela, os
  seus favoritos e configurações como o idioma, os nomes de cantores que você digitou e o acesso que
  um código liberou.
- **A máquina só salva os nomes dos cantores em um arquivo se você ligar a opção de guardar a
  noite.** Com ela ligada, os nomes e as músicas que cada cantor pediu ficam em `evening.json` e
  `evening.previous.json`, na pasta de dados da máquina. Começar uma nova noite apaga os dois
  arquivos, e desligar a opção também. Nenhum deles é enviado a lugar algum.

**No Android**, desinstalar um aplicativo apaga o que ele salvou no armazenamento privado. Se você
ligou o backup do Android, o Google pode guardar na sua conta do Google uma cópia das configurações
do aplicativo da máquina, da lista de músicas e das imagens que você adicionou. Ficam fora da cópia o
PIN, a senha, os códigos de acesso, os nomes dos cantores de uma noite guardada, os pacotes de músicas
e os bancos de sons. Quando você copia seus aplicativos para um aparelho novo, o Android também pode
copiar os pacotes de músicas e os bancos de sons que você adicionou. O restante também fica de fora
nesse caso. O aplicativo do controle remoto fica fora desse backup. Por isso, os favoritos só saem do
aparelho quando você mesmo os compartilha ou salva um backup deles.

**No iPhone e no iPad**, apagar um aplicativo apaga o que ele salvou. Se você faz backup do aparelho no
iCloud ou em um computador, esse backup inclui os favoritos e as configurações do controle remoto. A
cópia da lista de músicas fica de fora.

## Câmera

**Só o KaraokeMachine Remote usa a câmera, e só para ler um QR code de favoritos.** Ele pede
permissão quando você abre o leitor. O aplicativo lê a imagem no próprio aparelho, e não a salva nem
a envia a lugar algum. Você pode recusar e colar o código.

Os aplicativos não usam o microfone, a sua localização, os seus contatos nem as suas fotos.

## Compartilhamento e backup

Quando você compartilha uma pasta de favoritos por QR code, o código contém só o nome e as músicas
dessa pasta. Quando você salva um backup dos favoritos, o arquivo vai para onde você escolher, como o
aparelho ou um serviço de nuvem. A partir daí vale para o arquivo a política de privacidade desse
serviço.

## Crianças

Os programas não são direcionados a crianças e não coletam dados de ninguém.

## Mudanças e contato

As mudanças nesta política são publicadas nesta página, e o repositório guarda o histórico dela. Para
perguntas, abra uma issue em <https://github.com/rrgmc/karaokemachine/issues>.
