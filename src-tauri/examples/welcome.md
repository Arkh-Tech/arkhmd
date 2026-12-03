# Seus documentos. Sem distrações.

O **ArkhMD** é um visualizador Markdown da Arkh-Tech, desenvolvido para leitura de documentação, manuais e arquivos README. Este documento é um arquivo Markdown incorporado ao aplicativo, convertido pelo motor Rust.

> Etapa 04.1 · Use **Abrir**, Ctrl+O ou arraste um arquivo `.md` ou `.markdown` para ler seus documentos.

[Ir para HTML incorporado](#html-incorporado) · [Ir para segurança](#segurança-e-somente-leitura)

## Markdown em ação

Texto com **negrito**, *itálico*, ~~riscado~~ e `código inline`.

- Listas organizadas
  - Itens aninhados
- Citações e separadores
- Tabelas com alinhamento

1. Abrir o aplicativo.
2. Explorar o sumário.
3. Alternar entre os quatro temas.

### Lista de tarefas

- [x] Estrutura inicial
- [x] Motor Markdown e HTML
- [x] Abertura de arquivos externos
- [x] Âncoras internas
- [x] Links externos com confirmação
- [x] Imagens locais com autorização
- [ ] Imagens remotas

## Tabelas

| Recurso | Descrição | Etapa |
| :--- | :--- | ---: |
| Markdown | Formatação de documentos | 02 |
| HTML seguro | Elementos visuais permitidos | 02 |
| Arquivos locais | Seleção de documentos | 04 |

## Blocos de código

```rust
fn main() {
    println!("Olá, ArkhMD!");
}
```

```html
<p>Este código é mostrado como texto, sem execução.</p>
```

## HTML incorporado

<p style="color: green; font-weight: bold">Este parágrafo usa HTML e uma cor permitida.</p>
<p style="text-align: center">Este parágrafo está centralizado.</p>
<p>Texto com <mark>marcação</mark>, H<sub>2</sub>O e x<sup>2</sup>.</p>

<details>
<summary>Informações adicionais</summary>
<p>Este conteúdo expansível vem do próprio arquivo Markdown, sem JavaScript.</p>
</details>

---

## Segurança e somente leitura

Âncoras internas são permitidas. Ative um link web para confirmar a abertura no navegador padrão. Imagens locais referenciadas pelo documento podem ser carregadas após autorização da pasta; imagens remotas permanecem bloqueadas. Scripts e estilos não permitidos ficam bloqueados. A leitura é feita em Rust, sem acesso ao disco pelo documento e sem edição.

Arkh-Tech · ArkhMD 0.1.0
