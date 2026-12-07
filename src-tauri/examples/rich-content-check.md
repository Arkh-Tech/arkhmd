# Renderização avançada — tabelas, listas e HTML

## Tabelas Markdown

| Recurso | Situação | Quantidade |
| :--- | :---: | ---: |
| Pesquisa | Disponível | 128 |
| Zoom | Disponível | 9 |
| Código `inline` | Disponível | 64 |

| Uma | Duas | Três | Quatro | Cinco | Seis | Sete | Oito |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Acentuação | Alinhamento | **Negrito** | *Itálico* | Uma descrição comprida | `nome_de_variavel_muito_comprido_sem_espacos` | ~~Antigo~~ | Final |
| 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |

## Tabela HTML permitida

<table>
<caption>Resumo de recursos</caption>
<thead><tr><th colspan="2">Categorias</th><th style="text-align:right">Total</th></tr></thead>
<tbody><tr><td rowspan="2">Leitura</td><td>Pesquisa</td><td style="text-align:right">1</td></tr><tr><td>Zoom</td><td style="text-align:right">1</td></tr></tbody>
<tfoot><tr><td colspan="2">Total</td><td style="text-align:right">2</td></tr></tfoot>
</table>

## Listas e checklist somente leitura

3. Primeira etapa desta lista
   - Subitem com `código inline`.
   - Outro subitem.
4. Segunda etapa

   Um segundo parágrafo dentro do mesmo item.

- [x] Marcador concluído
- [ ] Marcador pendente
  - [x] Subtarefa concluída
  - [ ] Subtarefa pendente

## Citações e alertas

> Uma citação comum.
>
> > Citação aninhada.
>
> - Uma lista dentro da citação.

> [!TIP]
> Uma tabela e um bloco de código dentro de um alerta.
>
> | Chave | Valor |
> | --- | --- |
> | modo | leitura |
>
> ```rust
> fn main() {
>     println!("ArkhMD");
> }
> ```

## HTML semântico permitido

<dl><dt>Markdown</dt><dd>Formato de texto com marcações.</dd><dt>ArkhMD</dt><dd>Visualizador <strong>somente leitura</strong>.</dd></dl>

Use <kbd>Ctrl</kbd> + <kbd>F</kbd>, consulte <abbr title="Hypertext Markup Language">HTML</abbr> e leia a saída <samp>OK</samp>. Variável <var>x</var>, H<sub>2</sub>O, x<sup>2</sup> e <small>texto complementar.</small>

<figure><blockquote><p>Uma figura textual, sem recursos externos.</p></blockquote><figcaption>Legenda de exemplo.</figcaption></figure>

<details><summary>Detalhes recolhidos</summary><p>Texto pesquisável dentro de detalhes.</p><table><thead><tr><th>Coluna</th><th>Valor</th></tr></thead><tbody><tr><td>Estado</td><td>Local</td></tr></tbody></table></details>

<details open><summary>Detalhes abertos</summary><p>O estado de abertura continua associado ao documento.</p><pre><code>texto preservado
  com indentação</code></pre></details>

<article><h3>Artigo incorporado</h3><p>Não deve receber o padding do leitor principal.</p></article>

## Segurança (regressão)

O texto abaixo deve aparecer como código literal, nunca como conteúdo ativo:

```html
<script>alert('literal')</script>
```

<p style="text-align:center;color:green;position:fixed;background:url(https://example.invalid/test)">Apenas estilos finitos permitidos.</p>
<script>throw new Error('Não executar')</script>
