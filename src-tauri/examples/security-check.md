# Verificação de leitura segura

**Negrito**, *itálico* e Unicode: ação, árvore, 🌱.

| Coluna A | Coluna B |
| --- | --- |
| Texto | 123 |

<details><summary>Expandir</summary><p style="color:green">Texto permitido.</p></details>

<script>document.body.textContent = 'FALHA: script executado';</script>

<img src="https://example.invalid/image.png" onerror="alert('FALHA')">

<a href="javascript:alert('FALHA')">Link inativo</a>

<a href="https://example.invalid/">Destino remoto para consulta, sem conexão</a>

<p style="background:url(https://example.invalid/);position:fixed;color:green">Somente a cor permitida permanece.</p>

```html
<script>Este trecho deve aparecer como código literal.</script>
```
