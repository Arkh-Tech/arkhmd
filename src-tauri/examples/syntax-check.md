# Realce sintático — etapa 06.1

Alterne os quatro temas, pesquise `let version` e copie o código. O conteúdo não deve ser alterado pelas cores.

## Rust

```rust
// Acentuação: ação 🦀
fn main() {
    let version = "0.1.0";
    let literal = "<script>alert(1)</script> & <img src='https://example.test/x'>";
    println!("ArkhMD {}: {}", version, literal);
}
```

## TypeScript / JavaScript

```ts
interface Document {
    name: string;
    active: boolean;
}
const limit = 64;
```

```js
const docs = ['README.md', 'ROADMAP.md'];
console.log(docs.length);
```

## Python

```python
# Comentário
for name in ['ArkhMD', 'ArkhPad']:
    print(f'Olá, {name}')
```

## HTML e CSS

```html
<div class="example">Ação &amp; texto</div>
<script>console.log('somente texto');</script>
```

```css
.example { color: #22c55e; padding: 12px; }
```

## Outras gramáticas

```bash
printf '%s\n' "ArkhMD"
```

```json
{"name": "ArkhMD", "version": "0.1.0", "active": true}
```

```sql
SELECT name FROM documents WHERE active = 1;
```

```toml
[package]
name = "arkhmd"
version = "0.1.0"
```

## Fallback e segurança

```unknown-arkhmd-language
<example> & texto literal
```

```
Sem linguagem; deve permanecer texto simples.
```

Código inline: `let version = "0.1.0";`.

<span class="arkhmd-search-hit">Classe de controle inválida: não deve receber destaque.</span>

## Identificação de linguagem — etapa 06.2

Os rótulos acima devem aparecer na mesma barra do botão Copiar. Os aliases
abaixo devem mostrar Rust, TypeScript, C++, C# e Texto simples, mesmo quando
não houver gramática de realce disponível. Sem declaração ou com identificador
desconhecido, mostrar Código. Os rótulos não fazem parte do texto pesquisável
ou copiado. Metadados extras da cerca não devem aparecer no rótulo.

```RS title=exemplo
fn main() {}
```

```TS
const value: number = 42;
```

```c++
int main() { return 0; }
```

```c#
Console.WriteLine("ArkhMD");
```

```txt
Texto sem realce.
```

<pre><code class="language-rust arkhmd-code-actions">Classe composta inválida: rótulo genérico.</code></pre>
