# Teste de imagens locais

Ao abrir este arquivo, autorize a leitura das imagens referenciadas na pasta `examples` e suas subpastas. Se cancelar, o texto ainda deve aparecer, sem imagens carregadas. Reabra para testar outra escolha.

[Ir aos bloqueios](#bloqueios) · [Site de exemplo](https://example.org/)

## Markdown

![PNG de exemplo](images/arkh-sample.png)

![JPEG de exemplo](./images/arkh-sample.jpg)

![WebP de exemplo](images/arkh-sample.webp)

![GIF de exemplo](images/arkh-sample.gif)

![Nome com espaços e acentos](images/imagem%20com%20espa%C3%A7o.png)

## HTML incorporado

<figure>
  <img src="images/arkh-sample.png" width="180" alt="Imagem menor em HTML">
  <figcaption>Legenda e largura de 180 pixels, mantendo a proporção.</figcaption>
</figure>

<details>
<summary>Imagem dentro de detalhes</summary>
<img src="images/arkh-sample.jpg" alt="JPEG em detalhes">
</details>

## Bloqueios

As imagens abaixo não devem carregar:

- ![Arquivo inexistente](images/missing.png)
- ![Fora da pasta autorizada](../icons/32x32.png)
- ![Travessia codificada](%2e%2e/icons/32x32.png)
- ![Remota](https://example.invalid/image.png)
- <img src="file:///etc/passwd" alt="Arquivo absoluto">
- <img src="data:image/svg+xml,%3Csvg%3E%3C/svg%3E" alt="Data URL externa">

A imagem seguinte é local e deve carregar; o `srcset` remoto e o evento devem ser removidos:

<img src="images/arkh-sample.png" srcset="https://example.invalid/image.png 2x" onerror="alert(1)" alt="PNG local; srcset e evento devem ser removidos">

[Voltar ao início](#teste-de-imagens-locais)
