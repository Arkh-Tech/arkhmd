# Teste de destinos externos

[HTTPS](https://example.com/?a=1&b=2) · [HTTP](http://example.org/) · [Âncora interna](#fim)

<a href="https://example.com/?a=1&amp;b=2" target="_blank">Mesmo destino via HTML</a>

Clique em um link HTTP/HTTPS para solicitar a confirmação nativa do endereço. Cancelar não abre o navegador; confirmar solicita a abertura no navegador padrão. Repita o mesmo link após cancelar e teste também a âncora interna. Nenhuma conexão deve ocorrer dentro do visualizador.

## Bloqueios

- [Arquivo relativo](../README.md)
- [URL relativa ao protocolo](//example.org)
- <a href="javascript:alert(1)">JavaScript</a>
- <a href="file:///tmp/example.md">Arquivo local</a>
- <a href="https://user:secret@example.org/">Credenciais na URL</a>
- <a href="data:text/html,example">Data URL</a>
- <a href="https:///example.org">URL malformada</a>

<img src="https://example.invalid/image.png" alt="Imagem ainda bloqueada">

## Fim

[Voltar ao início](#teste-de-destinos-externos)
