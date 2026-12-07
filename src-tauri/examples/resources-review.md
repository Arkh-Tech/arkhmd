# Revisão de arquivos e imagens 08.6

Este documento contém apenas recursos sintéticos. Autorize a pasta local **examples** para testar os formatos estáticos. Não é necessário acessar a internet.

## Imagens estáticas — devem aparecer após consentimento

![PNG estático](images/arkh-sample.png)
![JPEG estático](images/arkh-sample.jpg)
![GIF estático](images/arkh-sample.gif)
![WebP estático](images/arkh-sample.webp)
![Nome com espaço](images/imagem%20com%20espaço.png)

## Imagens animadas — não devem carregar

![APNG bloqueado](images/animated-check.png)
![GIF animado bloqueado](images/animated-check.gif)
![WebP animado bloqueado](images/animated-check.webp)

## Recursos fora da política — sem acesso remoto

![Travessia bloqueada](../images/inexistente.png)
![Esquema file bloqueado](file:///inexistente.png)
![HTTP bloqueado](http://example.invalid/imagem.png)
![IP literal bloqueado](https://127.0.0.1/imagem.png)
![Domínio especial bloqueado](https://home.arpa/imagem.png)
![Data URL de entrada bloqueada](data:image/png;base64,AAAA)

O texto permanece legível mesmo quando os recursos são bloqueados.
