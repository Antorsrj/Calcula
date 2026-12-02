# Calcula

Calculadora científica **RPN** para Linux (GTK4). Visor da pilha à esquerda, teclado recolhível à direita com abas Básico, Científico e Conversão.

> English version: [README.md](README.md)

## Requisitos

- Rust estável (`rustup`)
- GTK 4 (no Arch/CachyOS: `gtk4`)

## Rodar a partir do código

```bash
./calcula.sh
# ou
cargo run
```

Se o proxy do `rustup` falhar no ambiente, use o toolchain direto:

```bash
export PATH="$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:$PATH"
cargo run
```

Há **uma instância** por sessão (`dev.calcula.Calcula`): uma segunda execução só traz a janela existente para frente.

## Instalar no usuário

```bash
make install
```

Instala em `~/.local` (binário, `.desktop` e ícone). Depois:

```bash
calcula
```

Remover:

```bash
make uninstall
```

Outras opções:

```bash
cargo install --path .
# ou só o release local
cargo build --release && ./target/release/calcula
```

## Uso RPN

A pilha cresce para cima; **X** é o topo. Digite um número e pressione **ENTER** para empurrá-lo. Operadores binários consomem Y e X e devolvem o resultado em X.

Exemplo: `3 ENTER 4 +` → `7`.

A vírgula é o separador decimal. Inteiros aparecem com vírgula final (`5,`), como em calculadoras RPN clássicas.

### Abas

| Aba | Conteúdo |
|-----|----------|
| **Básico** | Quatro operações, %, Δ%, raiz, potências, pilha, memória, UNDO |
| **Científico** | Trig, hiperbólicas, logs, fatorial, nCr/nPr, MOD, STO/RCL, … |
| **Conversão** | Unidades + constantes físicas (clique para empurrar na pilha) |

O botão **⟩** / **⟨** (ou **Ctrl+0**) recolhe o teclado e deixa só o visor.

### Pilha com o mouse

- Clique esquerdo num nível → copia para X  
- Clique direito → Copiar, Mover para X, Trocar com X, Apagar  

### Atalhos de teclado

| Tecla | Ação |
|-------|------|
| `0`–`9`, teclado numérico | Dígitos |
| `,` `.` | Decimal |
| `Enter` | ENTER |
| `+` `-` `*` `/` | Operações |
| `Backspace` | Apaga dígito / limpa entrada |
| `Esc` | Limpa a entrada |
| `Delete` | DROP |
| `^` | yˣ |
| `!` | n! |
| `%` | % |
| `S` / `⇧S` | sin / asin |
| `C` / `⇧C` | cos / acos |
| `T` / `⇧T` | tan / atan |
| `L` / `⇧L` | ln / eˣ |
| `N` / `⇧N` | log / 10ˣ |
| `Q` / `⇧Q` | √x / x² |
| `R` | 1/x |
| `P` | π |
| `E` / `⇧E` | EXP / e |
| `X` / `⇧X` | X↔Y / LAST x |
| `U` | UNDO |
| `A` | ANS |
| `M` | MOD |
| `D` | Cicla DEG/RAD/GRAD |
| `F` | Cicla ALL/FIX/SCI/ENG |
| `Ctrl+C` / `Ctrl+V` | Copiar / colar X |
| `Ctrl+Z` | UNDO |
| `Ctrl+Backspace` | CLS (limpa a pilha) |
| `Ctrl+1` `2` `3` | Aba Básico / Científico / Conversão |
| `Ctrl+0` | Recolhe ou mostra o teclado |

Preferências (aba, painel recolhido, tamanho da janela) ficam em `~/.config/calcula/settings.ini`.

## Testes

```bash
cargo test
make test
```

## Licença

MIT
