# Alertas Markdown

> [!NOTE]
> Informação complementar sobre o ArkhMD, com **negrito**, *ênfase* e `código inline`.

> [!TIP]
> Use Ctrl+F para pesquisar dentro do documento.
>
> - A pesquisa deve encontrar esta frase: teste de alerta.
> - O zoom e a troca de temas continuam disponíveis.

> [!IMPORTANT]
> O documento permanece somente leitura.

> [!WARNING]
> Feche a instância anterior antes de alterar o perfil gráfico.

> [!CAUTION]
> Leia comandos antes de executá-los. O ArkhMD não executa o código exibido.

## Código dentro de alerta

> [!TIP]
> Copie o exemplo abaixo e confira o texto exato em um editor externo.
>
> ```rust
> fn main() {
>     println!("Olá, ArkhMD!");
> }
> ```
>
> [Link interno](#controles)

## Controles

> Citação comum, com o estilo anterior.

> [!UNKNOWN]
> Este marcador desconhecido deve permanecer como texto.

`[!NOTE]` é código inline, não um alerta.

```markdown
> [!WARNING]
> Exemplo literal, não deve virar um alerta.
```

## Segurança

> [!NOTE]
> <span class="arkhmd-code-copy" onclick="alert(1)">Texto inerte</span>
> <script>alert(1)</script>

O conteúdo ativo deve ser removido, sem alterar as políticas de links e imagens.
