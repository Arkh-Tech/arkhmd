# Revisão de renderização — ArkhMD

Este documento reúne os recursos da etapa 06. Abra também `syntax-check.md` e `rich-content-check.md` para testar alternância e posição individual.

[Ir para Navegação](#navegação).

## Navegação

> [!NOTE]
> Pesquise `café 🐈` neste documento, incluindo o código colorido e os detalhes recolhidos.

> [!TIP]
> A cópia deve preservar o texto e a indentação, sem incluir o nome da linguagem ou as marcas da busca.
>
> ```rust
> fn main() {
>     let mensagem = "café 🐈";
>     println!("{}", mensagem);
> }
> ```

> [!IMPORTANT]
> Os checklists são somente leitura, e os alertas são conteúdo do documento.

> [!WARNING]
> Os links externos exigem confirmação nativa; não abra nada para realizar os testes visuais.

> [!CAUTION]
> A presença de um rótulo de linguagem não garante realce sintático.

> Uma citação comum, sem classe de alerta.

## Tabela, contraste e listas

<table><caption>Contraste em diferentes superfícies</caption><thead><tr><th><span style="color:green">Verde</span></th><th><a href="#navegação">Link interno</a></th><th><code><span style="color:green">Código verde</span></code></th></tr></thead><tbody><tr><td><span style="color:red">Vermelho</span></td><td><span style="color:blue">Azul</span></td><td>Normal</td></tr><tr><td><span style="color:green">Verde</span></td><td><span style="color:gray">Cinza</span></td><td><details><summary>Detalhes</summary>café 🐈</details></td></tr></tbody><tfoot><tr><td colspan="3"><span style="color:green">Rodapé verde</span></td></tr></tfoot></table>

| Um | Dois | Três | Quatro | Cinco | Seis | Sete | Oito |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | B | C | D | E | F | G | H |

- [x] Leitura
- [ ] Próxima etapa
  - Subitem

## Código sem gramática e detalhes

```unknown-arkhmd-language
  café 🐈 <tag>&
    segunda linha
```

<details><summary>Conteúdo recolhido</summary><p>café 🐈</p><pre><code class="language-text">  texto preservado
    café 🐈
</code></pre></details>

## Conteúdo inerte

O próximo exemplo deve permanecer literal, sem executar nada:

```html
<script>document.body.textContent = 'FALHA';</script>
```

Os elementos abaixo verificam a filtragem de atributos e classes. O texto seguro deve permanecer, sem criar controles ou links ativos.

<span class="arkhmd-code-copy">Texto sem controle privilegiado.</span>
<a href="javascript:alert(1)">Link inativo</a>
<p style="color:green;position:fixed;background:url(https://example.invalid/test)">Somente a cor permitida.</p>
<script>document.body.textContent = 'FALHA';</script>
