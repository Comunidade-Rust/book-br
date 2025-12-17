## Variáveis e Mutabilidade

Em [Armazenando Valores com Variáveis][storing-values-with-variables]<!-- ignore --> abordamos que, por padrão, variáveis são imutáveis. Essa é uma das formas que o Rust nos fornece para escrevermos código seguros e rápidos. Porém, veremos como você pode tornar variáveis imutáveis em variáveis mutáveis e também exploremos como e por que, Rust estimula o uso de variáveis imutáveis e quando não usar imutabilidade.

Quando dizemos que uma variável é imutável significa que uma vez que um valor é atribuído você não pode mudar. Para que entendamos melhor esse conceito, crie um novo projeto chamado  _variables_ na sua pasta de _projects_ e para isso você pode executar `cargo new variables`.

Então, na pasta chamada _variables_ abra _src/main.rs_ e substitua o código presente por:

<span class="filename">Nome do arquivo: src/main.rs</span>
 
```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-01-variables-are-immutable/src/main.rs}}
```
Salve e execute o programa usando `cargo run`. Você deverá receber uma mensagem de erro em relação à imutabilidade:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-01-variables-are-immutable/output.txt}}
```
Esse exemplo mostra como o compilador ajuda você a encontrar erros em seu programa. Mensagens de erro podem ser frustante, mas, na verdade, elas significam que o seu programa não está fazendo o que deveria e isso não significa que você não é um bom programador! Rustaceans experientes também recebem mensagens de erro.

A mensagem de erro `` cannot assign twice to immutable variable `x` `` é porque tentamos atribuir em segundo valor a variável `x` que até o momento é imutável.

Ao tentarmos atribuir novo valor a uma variável imutável é importante que os erros aconteçam em tempo de compilação, porque situações como essa levam a erros (bugs) no programa. Se em uma parte do programa assumimos que o valor dessa variável nunca mudará e depois em outra parte ocorre a mudança, possivelmente a primeira parte do seu código não faça o que você espera que faça. Erros desse tipo são difíceis de rastrear, especialmente quando a mudança ocorre apenas "algumas vezes". O compilador do Rust nos ajuda garantindo que uma variável definida como imutável ela seja de fato imutável e assim não precisamos ficar controlando isso manualmente.

Mutabilidade pode ser útil e conveniente. Embora variáveis sejam imutáveis por padrão é possível torna-lá mutável usando a palavra reservada `mut` imediatamente a frente do nome da variável como fizemos no [Capítulo 2][storing-values-with-variables]<!-- ignore -->. Adicionando o `mut` você sinaliza que em algum momento no seu código o valor inicialmente atribuído a variável será modificado.

Por exemplo, faremos umas mudanças em _src/main.rs_:

<span class="filename">Nome do arquivo: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-02-adding-mut/src/main.rs}}
```

Quando executamos o programa temos:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-02-adding-mut/output.txt}}
```
Agora é possível mudar `x` de `5` para `6` por usar `mut`. A decisão de usar ou não a mutabilidade depende do que você considera apropriado para situação.

<!-- Old headings. Do not remove or links may break. -->
<a id="constants"></a>

### Declarando Constantes
 Assim como variáveis imutáveis as _constants_ são valores que não aceita mudança, mas existe algumas diferenças entre constantes (`const`) e variaveis (`let`).

>[!CAUTION]
Não é permitido o uso de `mut` em constantes.

Declaramos constantes usando a palavra-chave `const`, nome e tipo. Iremos abordar tipo em [Tipos de dados][data-types]<!-- ignore -->, então não se preocupe com detalhes. Por enquanto vamos **sempre** informar o tipo.

Constantes também podem ser declaradas em qualquer escopo, até mesmo no escopo global e isso é bem útil possibilitando o uso em muitas partes do código.

A última diferença é que constantes são definidas com uma expressão constante. Por exemplo, uma `const` não pode ser resultado calculado em tempo de execução.

Exemplo:

```rust
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
```
A constante nomeada como `THREE_HOURS_IN_SECONDS` é o resultado da multiplicação de 60 (número de segundos em um minuto) multiplicado por 60 (número de minutos em uma hora) multiplicado por 3 (número de horas que queremos contar no programa). Em Rust é uma convenção para `const` usar todas as letras em UPPERCASE (letras maiúsculas) com uso de _underscore_ (`_`) entre as palavras. O compilador está pronto limitar a operação em tempo de compilação. O método escolhido nos permite entender melhor o código, assim não precisamos definir a constante com valor de 10.800. Mais detalhes em [Referências em Rust com constantes][const-eval].

O valor da constante é válida em todo o programa dentro do escopo que declaramos. Essa propriedade torna constantes muito útil para valores que podem ser usados diferentes partes do seu código, por exemplo, no **jogo da adivinhação** poderia ser o número máximo de tentativas aceitas para que o jogador erre.

Nome de constantes também auxilia na manutenção do código pelo fato de haver apenas um lugar em que a alteração precise ser feita em caso de mudanças.

### Shadowing

Como você viu no [Capítulo 2][comparing-the-guess-to-the-secret-number]<!-- ignore -->, você pode declarar uma nova variável com o mesmo nome de uma variável anterior. Rustaceans dizem que isso é um _shadowing_ da primeira variável pela segunda, o que significa que o valor que o compilador irá usar quando você chamar a variável será o da última atribuição.
De maneira prática a segunda variável "subscreve" a primeira, pegando qualquer uso da variável para si até que outra faça um novo _shadowing_ ou termine o escopo. Nós podemos "sombrear" uma variável usando o mesmo nome da variável precedido da palavra-chave `let`.

<span class="filename">Nome do arquivo: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-03-shadowing/src/main.rs}}
```
Primeiro, atribuímos a `x` um valor de `5`. Então, depois repetimos `let x =` pegando o valor original é somando `1`,  assim o valor de `x` passar ser `6`. Dentro de um escopo criado com `{}` o terceiro `let` também "subscreve temporariamente" o valor de `x` pela multiplicação do valor anterior por `2` nos dando um valor de `12`. Quando termina o escopo `x` volta a ser `6`. Essa saída:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-03-shadowing/output.txt}}
```

 Shadowing é diferente de uma variável `mut`! Se tivessemos usado a palavra `mut` teríamos um erro em tempo de compilação se acidentalmente tentarmos atribuir um novo valor a essa variável sem usar `let`. Assim, são mudanças que ocorrem no valor da variável e tornando imutavél novamente depois do shadowing.

Outra diferença é que estamos criando uma nova variável quando usamos `let` novamente e assim podemos mudar o tipo e o valor reutilizando o mesmo nome. Por exemplo, o programa pergunta ao usuário quantos espaços em branco há em um texto e desejamos armazenar esse valor como um número.

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-04-shadowing-can-change-types/src/main.rs:here}}
```
Repare que a primeira variável `sapces` é do tipo _string_ e a segunda é do tipo numero. Se não existisse Shadowing teríamos que criar duas variáveis, por exemplo, `spaces_str`e `spaces_num`, mas ao invés disso podemos simplesmente `spaces` para os dois tipos. Se tentarmos usar `mut` teremos um erro em tempo de compilação.

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-05-mut-cant-change-types/src/main.rs:here}}
```

O erro nos mostra que não podemos mudar o tipo da variável:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-05-mut-cant-change-types/output.txt}}
```
Agora que exploramos mais afundo como variáveis funcionam, veremos mais tipos de dados que podemos ter.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.html#comparing-the-guess-to-the-secret-number
[data-types]: ch03-02-data-types.html#data-types
[storing-values-with-variables]: ch02-00-guessing-game-tutorial.html#storing-values-with-variables
[const-eval]: ../reference/const_eval.html
