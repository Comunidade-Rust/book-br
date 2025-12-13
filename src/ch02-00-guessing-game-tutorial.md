# Programando jogo de adivinhação

Vamos iniciar uma introdução ao Rust, para isso iremos criar um jogo de adivinhação. Esse capítulo de introdução é para você se familiarizar com conceitos introdutórios. Abordaremos conceitos como `let`, `match`, métodos associados a funções, pacotes externos (crates) e muito mais! 

>[!WARNING]
Nos capítulos seguintes abordaremos esses temas de maneira mais detalhada. Esse capítulo é para praticarmos fundamentos.

Implementaremos o **Jogo de Adivinhação**. 

Funciona da seguinte forma: o programa gera um número inteiro entre 1 e 100, solicita ao usuário que digite um palpite sobre qual é o número gerado. O programa retorna se o palpite do usuário é maior, menor ou igual ao número gerado pelo sistema. Caso o usuário acerte deve mostrar uma mensagem de parabenização.

## Iniciando um novo projeto

Para iniciar um novo projeto, vá até a pasta _projects_ que você criou no capítulo 1 e crie um projeto usando Cargo:

```terminal
cargo new guessing_game
cd guessing_game
```
O primeiro comando `cargo new guessing_game` cria um projeto com o nome de _guessing_game_. O segundo comando `cd guessing_game` realiza a mudança para a pasta do projeto. 

>[!NOTE]
>  Ao iniciarmos um projeto o Cargo cria uma pasta com o mesmo nome do projeto, nesse exemplo acima, o cargo criou o projeto guessing_game com uma pasta chamada guessing_game

Veja o arquivo _Cargo.toml_ gerado:
<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial
rm -rf no-listing-01-cargo-new
cargo new no-listing-01-cargo-new --name guessing_game
cd no-listing-01-cargo-new
cargo run > output.txt 2>&1
cd ../../..
-->

<span class="filename">Arquivo: Cargo.toml</span>

```toml
{{#include ../listings/ch02-guessing-game-tutorial/no-listing-01-cargo-new/Cargo.toml}}
```
Como você viu no capítulo 1, o comando `cargo new` gera um novo programa com um "Hello, world!”. Você pode confirmar no arquivo _src/main.rs_.

<span class="filename">Nome do arquivo: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-01-cargo-new/src/main.rs}}
```
Agora você deve compilar o programa “Hello, world!” usando o comando `cargo run`. A saída no terminal deve ser algo como:

```console
{{#include ../listings/ch02-guessing-game-tutorial/no-listing-01-cargo-new/output.txt}}
```

Utilizamos o comando `run` quando desejar verificar rapidamente o programa.

>[!CAUTION]
Abra novamente o arquivo _src/main.rs_. Todo o código será escrito nesse arquivo.

## Processo de adivinhação

A primeira parte do programa é perguntar ao usuário qual é o seu palpite (entrada do usuário), processar e mostrar o número digitado pelo usuário. Para começar podemos digitar em _src/main.rs_

<Listing number="2-1" file-name="src/main.rs" caption="Code that gets a guess from the user and prints it">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:all}}
```
</Listing>

Código tem várias informações, vamos ver linha por linha. Até o momento a única maneira que temos de interagir com um usuário é através do Shell/terminal. Para processar entradas e saídas, para isso existe o "módulo" `io` (input/output) no Rust. O módulo `io` vem da **biblioteca padrão** conhecida como `std`:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:io}}
```

Rust tem um conjunto de itens na biblioteca padrão que pode ser usado dentro de todo o programa. Isso é chamado de _prelude_ (prelúdio) e você pode ver mais detalhes em [documentação da biblioteca prelúdio][prelude].

>[!NOTE]
Se o item que você quer usar não está no prelúdio, você precisa importá-lo explicitamente para o escopo do programa. O módulo `std::io` fornece diversos recursos úteis, como funções para ler entradas do usuário.

Como você viu no Capítulo 1 a função `main` é ponto de entrada do programa.

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:main}}
```

A sintaxe `fn` declara uma nova função. O parenteses vazio `()`, indica que essa função não está recebendo argumentos. O colchetes "`{`" inicia o corpo da função e o "`}`" indica o fim da função.

Você também viu no Capítulo 1 que `pritnln!` é uma macro que mostra as ‘strings’ na tela. 

Veja esse exemplo, o trecho imprime coisas para o usuário:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:print}}
```

### Armazenando os valores em variáveis.

Próximo passo é criar uma variável para armazenar o palpite do usuário. 

Por exemplo:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:string}}
```

Agora o jogo esta começando ficar interessante. Usamos a palavra reservada `let` para criar uma variável.

Por exemplo, criar uma nova variável chamada `macas` (maças) e guarda nela o valor 5:

```rust,ignore
let macas = 5;
```
Em Rust, variáveis são imutáveis por padrão. Isso significa que, uma vez atribuídos, seus valores não podem ser alterados. Discutiremos esse conceito em detalhes na seção [“Variáveis e Mutabilidade”][variables-and-mutability]<!-- ignore --> do Capítulo 3. 

>[!WARNING]
Para que uma variável seja mutável precisamos adicionar a palavra reservada `mut` antes do nome da variável. Exemplo:

```rust,ignore
let macas = 5; // imutavel
let mut bananas = 5; // mutavel
```

>[!NOTE]
`//` significa que é um comentário de uma linha. Assim como em outras linguagens o Rust ignorará tudo o que está após `//` em uma linha. Discutiremos em mais detalhes no [Capítulo 3][comments]<!-- ignore -->.

De volta ao jogo da adivinhação, você sabe que `let mut guess` irá criar uma variável chamada `guess`. O sinal de igual (`=`) é um sinal de atribuição, ou seja, o que vem depois de `=` é o valor atribuído a variável. A função retornará algo que é uma `String` e que surge com trecho `String::new`. Mais detalhes são abordados em [`String`][string]<!-- ignore -->.

O trecho `let mut guess = String::new();` cria uma variável vazia do tipo `String`.

O operador `::` em `String::new()` indica que `new()` é uma função associada ao tipo. Uma função associada foi definida no próprio tipo — neste caso, em String. A função `new()` cria uma nova String vazia. Muitos outros tipos também possuem uma função `new()`, pois esse nome é muito utilizado para criar e inicializar valores.

>[!WARNING]
**Nota do tradutor**: Caso essa explicação ainda pareça confusa, recomendo revisar os conceitos de `structs`.


### Recebendo dados de entrada do usuário.

Já abordamos a funcionalidade de input/output (entrada/saída) da biblioteca padrão com `use std::io;`. Agora, vamos usar o método `read_line` da função `stdin` do módulo `io`, para ler entradas do usuário. 

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:read}}
```
>[!NOTE]
**Nota do tradutor**: Embora não tenha sido abordado claramente, vale ressaltar que quando queremos usar algo que de alguma bibilioteca usamos a palavra reservada `use`.

Se você importou o módulo `io` com `use std::io;` no início do programa, você pode achar a função `stdin` usando `std::io::stdin`. A função `stdin` retorna um valor do tipo [`std::io::stdin`][iostdin]<!-- ignore -->, que representa a entrada do usuário que foi passada pelo terminal.

A linha `.read_line(&mut guess)` faz com que o programa leia o que o usuário digita no terminal e coloque esse texto dentro da variável `guess`. Usamos `&mut guess` para indicar que o conteúdo da variável pode ser alterado, permitindo que o texto digitado seja armazenado corretamente. A variável precisa ser mutável (`mut`) para que o programa possa atualizar o valor que ela contém.

O `&` indica que esse argumento ser usado em partes do seu código. É uma funcionalidade complexa, tudo o que você precisa saber por enquanto é que variáveis são imutáveis por padrão.

>[!NOTE]
>`&` é a notação para o que chamamos de Referência

Sendo assim, você precisa usar `&mut guess` ao invés de `&guess` para tornar a variável mutável. No (Capítulo 4) será explicado de forma detalhada sobre referência.

<!-- Old headings. Do not remove or links may break. -->

<a id="handling-potential-failure-with-the-result-type"></a>

### Tratando possíveis erros com `Result`

Esse trecho:
```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:read}}
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:expect}}
```

Poderíamos escrever esse código assim:

```rust,ignore
io::stdin().read_line(&mut guess).expect("Erro ao ler a entrada");
```
Porém, um trecho longo de código dificulta a leitura, então é boa prática quebrar esse trecho de código. Continuaremos entendendo cada linha de código. 

A terceira linha:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:expect}}
```

Como visto anteriormente, o método `read_line` coloca o valor informado pelo usuário em uma variável do tipo `string`. Além disso, ele também retorna um valor do tipo `Result`. O [`Result`][result]<!--ignore --> é um tipo especial que indica se a operação deu certo ou se houve algum erro. O objetivo do `Result` é permitir que o programa capture e trate erros de forma segura. Chamamos cada possibilidade de _variant_. No [Capítulo 6][enums]<!-- ignore -->, explicaremos _enums_ e _variants_ com mais detalhes. 

As duas possibilidades do `Result` são `Ok` e `Err`. O `Ok` indica que deu tudo certo e armazena o valor informado pelo usuário. O `Err` significa que a operação falhou e contém informações sobre o erro. 

Valores do tipo `Result` podem representar vários tipos de dados, mas possuem métodos próprios. Um deles é método [`expect`][expect]<!-- ignore -->. Se o `Result` for um `Err`, o `expect` faz o programa parar e mostra a mensagem que você passou como argumento. No caso de `read_line`, retornar um `Err` normalmente significa que houve algum problema no sistema operacional ao tentar ler a entrada do usuário.
Se o `Result` for um `Ok`, o `expect` simplesmente pega e retorna o valor. No jogo da adivinhação, esse valor é o número digitado pelo usuário.

Se não usar `expect` o programa compilará, mas te mostrará um aviso:

```console
{{#include ../listings/ch02-guessing-game-tutorial/no-listing-02-without-expect/output.txt}}
```
Rust avisará que utilizar o valor do tipo `Result` vindo de um `read_line` sem tratamento correto contribui para que o programa seja frágil a possíveis erros.

Hoje em dia, a forma recomendada de lidar com avisos e erros em Rust é escrevendo código próprio para tratamento de erro. Porém, no nível em que estamos neste capítulo, deixaremos o programa encerrar caso algo dê errado. Por isso, usaremos `expect` sempre que necessário. Vamos abordar sobre a recuperação de erro no [Capítulo 9][recover]<!-- ignore -->.

### Mostrando valores usando `println!` com Placeholders

Antes do fim do fechamento dos colchetes, temos mais uma linha para abordar:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:print_guess}}
```
Essa linha mostra o que contém na string inserida pelo usuário. O `{}` indica um espaço onde um valor será colocado. Sempre que você quiser mostrar o valor de uma variável, basta colocar `{}` no texto e passar a variável depois da vírgula no `println!()` ou passar a variável dentro de `{}` como no exemplo do jogo. Também pode ser feito assim:

```rust
let x = 5;
let y = 10;

println!("x = {x} e y + 2 = {}", y + 2);
```

O código deverá imprimir `x = 5 e y + 2 = 12`.

### Testando a primeira parte

Vamos testar a primeira parte do jogo. Execute `cargo run`:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-01/
cargo clean
cargo run
input 6 -->

```console
$cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.44s
     Running `target/debug/guessing_game`
Adivinhe o número!
Por favor, digite o seu palpite:
6
Seu palpite é: 6
```
Até aqui a primeira parte do jogo está pronta: Pegamos o palpite do usuário através do teclado e mostramos.

## Gerando um número secreto

Agora, precisamos gerar um número secreto que o usuário deve tentar adivinhar. O número secreto deve ser diferente toda vez que o programa for iniciado. Podemos usar um número aleatório entre 1 e 100. Rust não possui a funcionalidade de gerar números aleatórios na biblioteca padrão, mas o time Rust disponibiliza através do [crate `rand`][randcrate].

<!-- Old headings. Do not remove or links may break. -->
<a id="using-a-crate-to-get-more-functionality"></a>

### Melhorando funcionalidades com um crate

Um crate é uma coleção de arquivos de códigos fonte. O projeto que construímos é um binário executável. Crate `rand` é uma biblioteca que contém códigos que podem usados por outros programas, mas nada acontece se um crate for executado sozinho.

Cargo é o responsável por fazer o gerenciamento de _crates_. Antes de escrevermos códigos usando `rand` precisamos modificar o arquivo _Cargo.toml_ para incluir o crate como uma dependência. Abra o arquivo _Cargo.toml_, vá para a última linha, abaixo da seção [`dependencies`] que o Cargo criou para você. Garanta que você especificou `rand` exatamente com o número da versão que estamos usando aqui ou talvez o tutorial não funcione.

<!-- When updating the version of `rand` used, also update the version of
`rand` used in these files so they all match:
* ch07-04-bringing-paths-into-scope-with-the-use-keyword.md
* ch14-03-cargo-workspaces.md
-->

<span class="filename">Nome do arquivo: Cargo.toml</span>

```toml
{{#include ../listings/ch02-guessing-game-tutorial/listing-02-02/Cargo.toml:8:}}
```
No arquivo _Cargo.toml_, tudo que está depois de um _header_ faz parte dele até que outro _header_ se inicie. Em [`dependencies`] você informou ao Cargo que há uma biblioteca externa que o seu programa precisa. Neste caso vamos especificar a versão `0.8.5`. Cargo é capaz de entender um [Versionamento Semântico][semver]<!-- ignore --> (alguma vezes chamado de _SemVer_), que é uma maneira de escrever número de versões. Especificar `0.8.5`  é uma forma abreviada para `^0.8.5`, que significa qualquer versão que seja maior ou igual a `0.8.5`, mas menor que a versão `0.9.0`.

Essa é a forma que o Cargo usa para encontrar versões de outras dependências que sejam compatíveis com a versão que você especificou (as chamadas dependências das dependências). Qualquer versão maior ou igual a `0.9.0` não é garantida de funcionar com os exemplos deste capítulo.

Sem mudar qualquer parte do código, vamos construir o projeto executando `cargo build`

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-02/
rm Cargo.lock
cargo clean
cargo build -->

<Listing number="2-2" caption="saída após adicionar o crate `rand` como uma dependência e depois de executar o comando `cargo build`">

```console
$ cargo build
  Updating crates.io index
   Locking 15 packages to latest Rust 1.85.0 compatible versions
    Adding rand v0.8.5 (available: v0.9.0)
 Compiling proc-macro2 v1.0.93
 Compiling unicode-ident v1.0.17
 Compiling libc v0.2.170
 Compiling cfg-if v1.0.0
 Compiling byteorder v1.5.0
 Compiling getrandom v0.2.15
 Compiling rand_core v0.6.4
 Compiling quote v1.0.38
 Compiling syn v2.0.98
 Compiling zerocopy-derive v0.7.35
 Compiling zerocopy v0.7.35
 Compiling ppv-lite86 v0.2.20
 Compiling rand_chacha v0.3.1
 Compiling rand v0.8.5
 Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
  Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.48s
```

</Listing>

>[!NOTE]
Talvez números de versão diferentes apareçam para você, mas não tem problema, todas elas são compatíveis com o código — obrigado, _SemVer_. Dependendo do seu sistema operacional, algumas linhas podem aparecer de forma diferente ou em outra ordem.

Quando adicionamos um dependência externa, o Cargo busca as últimas versões de tudo que essa dependência precisa através do _registry_ do [Crates.io][cratesio]. Crates.io é onde pessoas do ecosistema Rust compartilha projetos _open source_ para outros usarem.

Depois o Cargo verifica `[dependencies]` e baixa qualquer crate que ainda não tenha sido baixado. Até aqui nosso projeto só necessita do _crate_ `rand` como dependência. Depois de baixar os _crates_ Rust compila o projeto e as dependências externas passam ficar disponíveis para uso.

>[!NOTE]
> Cargo também irá buscar as dependências que o `rand` precisa para funcionar. Isso são as dependências da dependência que foi citado anteriormente

Se você não executar nenhuma mudança no seu código e executar `cargo build` você não verá nada depois de `Finished`. Cargo reconhece quando esta tudo pronto e nada foi modificado seja no seu arquivo _Cargo.toml_ ou qualquer mudança simples no seu código. Como nesse caso nada foi alterado nas suas dependências o Cargo sabe que não precisa buscar alterações para elas.

Se você abri o arquivo _src/main.rs_ e fazer qualquer alteração, salvar e executar o build novamente verá novas saídas.

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-02/
touch src/main.rs
cargo build -->

```console
$ cargo build
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
```
Essas linhas demonstram que o Cargo precisou atualizar devido à pequena alteração no arquivo _src/main.rs_. 

<!-- Old headings. Do not remove or links may break. -->
<a id="ensuring-reproducible-builds-with-the-cargo-lock-file"></a>

#### Garantindo a reprodução das compilações

>[!CAUTION]
> **Aviso do tradutor**: Se você é iniciante e nunca ouviu ou precisou falar "Na minha máquina funciona!", calma esse momento irá chegar. Então, como o Rust reduz esse tipo de situação?

Cargo possui um mecanismo que garante que você — ou qualquer outra pessoa — consiga gerar o mesmo _artifact_ toda vez que o código for compilado. Isso acontece porque o Cargo usa sempre as mesmas versões das dependências que você especificou, até que você decida alterá-las.

Por exemplo, imagine que na próxima semana seja lançada a versão 0.8.6 do crate `rand`. Ela pode incluir uma correção importante de bug, mas também trazer uma alterações que quebre o seu código. Para evitar esse tipo de problema, o Rust cria o arquivo `Cargo.lock` na primeira vez que você executa o comando `cargo build`. Esse arquivo registra exatamente as versões das dependências usadas pelo seu projeto, garantindo builds reproduzíveis.

Quando você compila um projeto pela primeira vez, o Cargo identifica todas as versões das dependências que atendem aos critérios definidos e registra essas versões no arquivo _Cargo.lock_.
Nas próximas compilações, o Cargo percebe que o _Cargo.lock_ já existe e utiliza exatamente as versões que foram registradas ali, em vez de procurar novamente por versões compatíveis. Isso garante que o build seja automaticamente reproduzível.
Em outras palavras, seu projeto continuará usando a versão 0.8.5 (e tudo o que ela precisa) até que você decida atualizá-la manualmente, justamente graças ao arquivo _Cargo.lock_. Esse arquivo é essencial para manter builds consistentes, ele normalmente é incluído no controle de versão junto com o restante do código do projeto.

>[!WARNING]
> **Nota do tradutor** NUNCA altere o arquivo _Cargo.lock_ manualmente. Se você precisar atualizar uma dependência, faça isso no arquivo _Cargo.toml_ ou `cargo update`, dessa forma o Cargo será responsável por buscar as versões corretas, baixar as dependências e ajustar automaticamente o _Cargo.lock_ conforme necessário.

#### Atualizando um Crate

Quando você realmente quiser atualizar um crate, pode usar o comando _cargo update_. Esse comando ignora temporariamente o conteúdo do arquivo _Cargo.lock_ e procura pelas versões mais recentes que ainda atendem às restrições definidas no Cargo.toml. Depois disso, o Cargo atualiza o _Cargo.lock_ com as novas versões encontradas.
Por padrão, sem o _cargo update_, o Cargo só procura versões dentro do intervalo permitido — por exemplo, versões maiores que 0.8.5 e menores que 0.9.0. Assim, se o crate `rand` lançar as versões 0.8.6 e 0.999.0, apenas a 0.8.6 será considerada válida dentro desse intervalo.

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-02/
cargo update
assuming there is a new 0.8.x version of rand; otherwise use another update
as a guide to creating the hypothetical output shown here -->

```console
$ cargo update
    Updating crates.io index
     Locking 1 package to latest Rust 1.85.0 compatible version
    Updating rand v0.8.5 -> v0.8.6 (available: v0.999.0)
```

O Cargo simplesmente ignora a versão 0.999.0. Nesse ponto, você também perceberá uma atualização no arquivo _Cargo.lock_, indicando que a versão do crate rand que está sendo usada agora é a 0.8.6.
Para usar a versão 0.999.0 do `rand` — ou qualquer versão da série 0.999.x — você precisaria alterar o arquivo _Cargo.toml_ para algo como o exemplo abaixo. (Mas não faça essa alteração agora, pois os próximos exemplos assumem que você continua usando a versão 0.8 do rand.)

```toml
[dependencies]
rand = "0.999.0"
```
Na próxima vez que você executar `cargo build`, o Cargo atualizará o registro de crates disponíveis e reavaliará os requisitos do `rand` de acordo com a nova versão que você especificou.

[Cargo][doccargo]<!-- ignore --> e [ seu ecosistema][doccratesio]<!-- ignore -->, discutiremos no Capítulo 14. Por enquanto, tudo o que você precisa saber é que o Cargo torna o processo de reuso de bibliotecas mais fácil, então Rustaceans podem escrever pequenos projetos que utilizam muitos pacotes.

### Gerando um número aleatório

Agora, vamos usando `rand` para gerar um número aleatório que deverá ser adivinhado pelo usuário.

Atualize o arquivo _src/main.rs_:

<Listing number="2-3" file-name="src/main.rs" caption="Código para gerar um número aleatório">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-03/src/main.rs:all}}
```
</Listing>

Primeiro, adicionamos a linha use `rand::Rng;`. A trait `Rng` define os métodos que os geradores de números aleatórios implementam, e essa trait precisa estar no escopo para que possamos usar esses métodos. O Capítulo 10 abordará traits em detalhes.

Em seguida, adicionamos duas linhas no meio do código. Na primeira delas, chamamos a função `rand::thread_rng`, que nos fornece um número gerado de forma aleatória usando à thread atual inicializada pelo sistema operacional.
Depois disso, chamamos o método `gen_range`. Esse método é definido pela trait `Rng`, que colocamos em escopo com a instrução `use rand::Rng;`. O método `gen_range` recebe uma expressão de intervalo como argumento e gera um número aleatório dentro desse intervalo. O tipo de intervalo usado aqui segue o formato `start..=end`, que é inclusivo tanto no limite inferior quanto no superior. Por isso, usamos 1..=100 para solicitar um número entre 1 e 100.

>[!NOTE]
> Você NÃO irá aprender em um dia quais traits, métodos e funções usar de um crate. Cada crate tem uma documentação com instruções de como usar. 
> Outra funcionalidade do Cargo é que se você executar o comando `cargo doc --open` ele irá construir localmente toda a documentação disponibilizada por suas dependências e abrir no seu navegador. Se você estiver interessado em outras funcionalidades do crate `rand` execute o comando `cargo doc --open` e clica em `rand` barra lateral esquerda.

A segunda linha mostra o número secreto. Isso nos ajuda a testar o programa enquanto estamos desenvolvendo, mas iremos deletar essa linha na versão final. Não pode ser considerado um jogo se o programa mostra resposta assim que inicia.

Teste seu código algumas vezes:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-03/
cargo run
4
cargo run
5
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/guessing_game`
Adivinhe o número!
O número secreto é: 7
Por favor insira seu palpite.
4
Seu palpite é: 4

$ cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/guessing_game`
Adivinhe o número!
O número secreto é: 83
Por favor insira seu palpite.
5
Seu palpite é: 5
```
Você verá diferentes números aleatórios e se eles estiverem entre 1 e 100, fizemos um bom trabalho!


## Comparando o palpite com número secreto

Agora que temos o palpite do usuário e um número aleatório, então podemos compara-los. 

>[!NOTE]
Esse código não irá compilar por enquanto, mas vamos explicar.

<Listing number="2-4" file-name="src/main.rs" caption="Tratando valores e comparando dois números">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-04/src/main.rs:here}}
```

</Listing>

Adicionamos outra declaração `use` com `std::cmp::Ordering` que traz um tipo `Ordering` da biblioteca padrão. O `Ordering` é um outro tipo de _enum_ que tem as variantes `Less`, `Greater`e `Equal`. Esses são as três possibilidades possíveis ao compararmos 2 números.

Em seguida adicionamos cinco novas linhas que usam o tipo `Ordering`. O método `cmp` compara duas coisas e pode ser usado em tudo que possa ser comparado - exemplo, a comparação entre o `guess` e `secret_number` - isso irá retornar uma variante de `Ordering` dentro do escopo que declaramos. Usamos uma [`match`][match]<!-- ignore --> expression para tomar uma decisão com base na variante retornada de `Ordering` ao comparar os valores de `guess` e `secret_number` usando `cmp`.

Uma `match` _expression_ é feita de _arms_. Um _arm_ é um _pattern_ que será comparado, o código deverá ser executado fornecendo ao `match`o valor que será comparado com o _arm's pattern_. _Patterns_ e `match` são ferramentas poderosas do Rust. Eles permitem declarar várias situações em que seu código pode "cair" e garante que você trate todas essas situações. Essas funcionalidades serão abordadas nos Capítulo 6 e Capítulo 19.

Vamos imaginar um exemplo: Suponha que o usuário tenha chutado 50 e que o número secreto gerado aleatoriamente desta vez seja 38.

Quando compara 50 e 38 o método `cmp` retorna `Ordering::Greater` porque 50 é maior que 38. A `match`expression inicia a comparação. para situação em que o palpite é maior que o número secreto, e ignora `Ordering::Less`. Então, como o palpite é maior que o número secreto o código associado a `Ordering::Greater` é executado que no caso é mostrar no terminal `Seu palpite é maior que o número secreto!`.

De qualquer forma o código ainda não compila

<!--
The error numbers in this output should be that of the code **WITHOUT** the
anchor or snip comments
-->

```console
{{#include ../listings/ch02-guessing-game-tutorial/listing-02-04/output.txt}}
```

Esse erro ocorre por um _mismatched types_, ou seja, incompatibilidade de tipos. Isso porque o Rust tem uma sistema de tipagem estática muito forte. Embora também seja possível inferência de tipos. Quando escrevemos `let mut guess = String::new()`, Rust infere que a variável `guess` é uma `String`. Por outro lado o `secret_number` é do tipo numérico.

Números em Rust podem ser `i32` para números positivos de 32 bits; `u32` para números positivos e negativos de 32 bits; `i64` para números positivos de 64 bits e assim em diante. Quando não declarado previamente o tipo padrão é `i32` como no caso de `secret_number`. O erro aconteceu porque como não declaramos o tipo de `secret_number`o Rust inferiu um tipo não numérico (`String`) e em Rust não é possível comparar uma `String` com `i32`

Assim, devemos converter a `String` fornecida pelo usuário em um tipo numerico para que possamos fazer as comparações. Nesse caso vamos adicionar uma linha no corpo da  função `main`:

<span class="filename">Nome do arquivo: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-03-convert-string-to-number/src/main.rs:here}}
```

Essa é a linha:

```rust,ignore
let guess: u32 = guess.trim().parse().expect("Por favor, insira um número!");
```
>[!WARNING]
**Nota do tradutor**: Observe atentamente que o código possui `let mut guess = String::new();` e `let guess: u32`

Criamos uma variável chamada `guess`. Mas o programa já não tem um variável chamada `guess`?. Tem, mas o Rust permite que façamos uma "sombra" do valor anterior de `guess`(isso é o que é chamado de _shadowing_) com um novo valor, assim conseguimos usar o mesmo nome sem a necessidade de criar variaveis diferentes, por exemplo `guess_string`e `guess_numero`. Mais detalhes será abordado no [Capítulo 3][shadowing]<!-- ignore -->, por enquanto sabemos que esse um dos uso dessa funcionalidade é a "coexistencia" de váriaveis de mesmo nome e que armazena valores diferentes tipos.

Nós vinculamos a variável a expressão `guess.trim().parse()`. O trecho `guess` na expressão de refere ao valor original da variável `guess` que contém uma `string`. O método `trim`é elimina espaços em branco do início e do fim antes que façamos a conversão de `string`para `u32`.

Muitos usuários pressionam <kbd>enter</kbd> (Windows) ou <kbd>return</kbd> (macOS) para enviar o input e ao armazenar o valor na variável `guess` o sistema adiciona o caractere de nova linha. Exemplo, se o usuário pressiona <kbd>5</kbd>  e em seguida preesiona <kbd>enter</kbd> ou <kbd>return</kbd>, a variável `guess` armazena o valor `5\n`. O `\n` representa uma nova linha e o método `trim` elimina do início ou fim caracteres como `\n` ou `\r\n`, ficando apenas 5.

O [`parse`][parse]<!-- ignore -->  é um método de strings que converte uma string em um valor de outro tipo. No jogo usamos para converter a `string` 5 em um número 5. Nesses casos precisamos dizer ao Rust o exato tipo de número que queremos usando `let guess: u32`. Os dois pontos (`:`)  depois de `guess` é que informa ao compilador do rust o tipo de número que queremos, o `u32`. Você aprenderá mais sobre tipos de número no [Capítulo 3][integers]<!-- ignore -->.

Usar essa notação de `u32` permite ao inferir que `secret_number` é do tipo `u32`. Assim é possível realizar a comparação dos valores pois os dois possuem o mesmo tipo!

>[!WARNING] 
O método `parse` no jogo funcionou convertendo um valor armazenado incialmente como string, que pode ser convertido para número.

Exemplo, se a _string_ possui um valor não numerico como`A👍%`, não é possível converter isso em um número. Isso levará a uma falha, o método `parse` retorna um tipo `Result` como o método `read_line` faz. Assunto já abordado em [“Tratando possiveis erros com `Result`](#handling-potential-failure-with-result)<!-- ignore -->. Vamos novamente tratar o `Result` com `expect`. Se o `parse` retorna uma variante `Err` pois não pode criar um número a partir da string o `expect` irá quebrar o programa e mostrará a menssagem que foi passada. Se o `parse` foi concluído com sucesso irá retornar a variante `Ok` e o valor.

Vamos tentar executar o programa:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/no-listing-03-convert-string-to-number/
touch src/main.rs
cargo run
  76
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.26s
     Running `target/debug/guessing_game`
Adivinhe o número!
O número secreto é: 58
Por favor insira seu palpite.
  76
Seu palpite é: 76
O número secreto é menor!
```

Ótimo! Mesmo que pudesse existir espaços em branco o programa removeu e mostrou que o usuário digitou o número 76. Execute o programa mais algumas vezes e teste diferentes comportamentos como o número correto, maior ou menor.

Nós temos um belo jogo funcionando agora, mas o jogado pode adicionar apenas um palpite. Vamos ajustar isso adicionando um loop!


## Aceitando múltiplos palpites com loop

A palavra-chave `loop` cria um loop (recursividade) dando o usário mais chances de acertar o `secret_number`.

<span class="filename">Nome do arquivo: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-04-looping/src/main.rs:here}}
```

Agora movemos tudo que estava na captura de entrada do usuário em um loop. As linhas devem ser identadas com quatro espaços, assim o programa irá perguntar por papites para sempre e isso adiciona um novo problema. Assim o usuário não pode sair do jogo!

Na verdade o usuário sempre pode interromper o terminal usando o atalho <kbd>ctrl</kbd>-<kbd>C</kbd> no Windows ou mac. Mas também existe uma outra maneira menos estavél de sair do programa, como mencionado na discussão sobre o `parse` em [Comparando o palpite com número secreto](#comparing-the-guess-to-the-secret-number)<!-- ignore -->, se o usuário inserir um valor não numerico o programa irá quebrar. 

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/no-listing-04-looping/
touch src/main.rs
cargo run
(too small guess)
(too big guess)
(correct guess)
quit
-->

Podemos adicionar uma forma mais vantajosa do usuário sair do programa. Assim:

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s
     Running `target/debug/guessing_game`
Adivinhe o número!
O número secreto é: 59
Por favor insira seu palpite.
45
Seu palpite é: 45
O número secreto é maior!
Por favor insira seu palpite.
60
Seu palpite é: 60
O número secreto é menor!
Por favor insira seu palpite.
59
Seu palpite é: 59
Voê acertou!
Por favor insira seu palpite.
quit

thread 'main' panicked at src/main.rs:28:47:
Please type a number!: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Ao digitar `quit` o terminal encerra o jogo e também não permite avisar que o usuário pode inserir outro valor. Isso é quase ótimo, mas também queremos que o programa pare ao acertar o número secreto

### Saindo após um palpite correto

Vamos adicionar um trecho que para o código quando usuário acertar o palpite. Vamos usar o `break`

<span class="filename">Nome do arquivo: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-05-quitting/src/main.rs:here}}
```
Adicionar `break` depois de `Você acertou!` faz que o programa encerre o `loop` quando o usuário acertar o número. Nesse caso sair do `loop` significa sair do programa, por isso o loop faz parte da `main`.


### Tratando Entradas Inválidas

Futuramente iremos refinar o comportamento do jogo evitando que o programa pare de funcionar (_crash_)  quando o usuário digitar um valor não numerico.

<Listing number="2-5" file-name="src/main.rs" caption="Ignorando entrada de valores não numericos.">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-05/src/main.rs:here}}
```

</Listing>

Nós mudamos a chamada de `expect` para um `match`, ou seja, se o `parse` conseguir converter a _string_ em um número isso fará a _variant_ `Ok` retornar um número, caso contrário enquanto a _variant_ for `Err` o programa pergunta novamente o palpite.

>[!TIP]
O uso do underscore/underline, `_`, é uma maneira de capturar qualquer valor. Nesse caso é como se disséssemos "pega tudo que tem dentro de `Err` e vai para próxima parte" e nesse caso temos a palavra-chave `continue` que diz ao computador deve continuar e isso, nesse caso, fara entrar no `loop`novamente.

Agora nosso programa ignora tudo o que não for número. Vamos testar:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-05/
cargo run
(too small guess)
(too big guess)
foo
(correct guess)
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
     Running `target/debug/guessing_game`
Adivinhe o número!
O número secreto é: 61
Por favor insira seu palpite.
10
Seu palpite é: 10
O número secreto é maior!
Por favor insira seu palpite.
99
Seu palpite é: 99
O número secreto é menor!
Por favor insira seu palpite.
61
Seu palpite é: 61
Você acertou!
```
Show de bola! Com uma pequena mudança no final permitiu sairmos do jogo. Lembrando que o programa continua mostrando o número secreto. Isso só funciona para teste, mas não é legal durante o jogo com usuário. Vamos apagar o `println!` que mostra o `secret_number.

<Listing number="2-6" file-name="src/main.rs" caption="Complete o jogo">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-06/src/main.rs}}
```

</Listing>

Construímos com sucesso em jogo de adivinhação.

## Resumo

Esse projeto foi um "mão na massa" para introduzir conceitos do Rust: `let`, `match`, funções, uso de crates externos, e muitos mais.
Nós próximos capítulos iremos rever esse conceitos com mais detalhes e outros detalhes como tipo de dados. Capítulo 4 vamos entender o que _ownership_ (uma funcionalidade que faz de Rust diferente). Capítulo 5 abordaremos `struct` e sintaxe. Capítulo 6 vamos explorar como usar _enums_.

[prelude]: ../std/prelude/index.html
[variables-and-mutability]: ch03-01-variables-and-mutability.html#variables-and-mutability
[comments]: ch03-04-comments.html
[string]: ../std/string/struct.String.html
[iostdin]: ../std/io/struct.Stdin.html
[read_line]: ../std/io/struct.Stdin.html#method.read_line
[result]: ../std/result/enum.Result.html
[enums]: ch06-00-enums.html
[expect]: ../std/result/enum.Result.html#method.expect
[recover]: ch09-02-recoverable-errors-with-result.html
[randcrate]: https://crates.io/crates/rand
[semver]: http://semver.org
[cratesio]: https://crates.io/
[doccargo]: https://doc.rust-lang.org/cargo/
[doccratesio]: https://doc.rust-lang.org/cargo/reference/publishing.html
[match]: ch06-02-match.html
[shadowing]: ch03-01-variables-and-mutability.html#shadowing
[parse]: ../std/primitive.str.html#method.parse
[integers]: ch03-02-data-types.html#integer-types
