# ARA 151 — Música do Zero

![Demonstração do ARA 151](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: teclas de piano com uma tecla roxa acesa">

**Ritmo, notas e ouvido musical para iniciantes — toque no piano da tela e entenda o que está ouvindo, sem sair da sua máquina.**

O ARA 151 é um professor de bolso para quem está começando: monta escalas e
acordes com as frequências de cada nota, traduz BPM em milissegundos,
gera treino de ouvido (intervalos) e traz um piano de duas oitavas tocável
no navegador via WebAudio. Em Rust, sem nenhuma crate externa, 100% local.

## O que ele faz

- **Escalas de verdade** — maior, menor natural, pentatônica e blues em
  qualquer tônica (Dó, Ré#, Sol…), com nome, grau e frequência em Hz
  (temperamento igual, Lá4 = 440 Hz).
- **Acordes** — tríade maior/menor da tônica, tocável de uma vez.
- **Ritmo traduzido** — BPM vira ms por tempo, colcheia, semicocheia e
  duração do compasso 4/4; metrônomo visual e sonoro na página.
- **Treino de ouvido** — 8 perguntas determinísticas: ouça duas notas e
  escolha o intervalo (2ª menor, 5ª justa…) entre 4 opções, com placar.
- **Piano herói** — Dó4 a Si5, teclas brancas e pretas clicáveis, com a
  nota e a frequência mostradas a cada toque.

## Demonstração (valores conferidos)

```console
$ ./bin/ara151 demo
```

Resultado: escala de **Dó maior** — Dó4 261,6 Hz, Ré4 293,7 Hz, Mi4 329,6 Hz,
Fá4 349,2 Hz, Sol4 392,0 Hz, Lá4 440,0 Hz, Si4 493,9 Hz, Dó5 523,2 Hz
(a oitava dobra a frequência) — acorde **Dó + Mi + Sol** e, a **90 BPM**,
1 tempo = 666 ms, colcheia = 333 ms, compasso 4/4 = 2,67 s.

![Interface: piano em dashboard escuro com neon roxo](assets/print.png)

![Gráfico da demo: frequências da escala de Dó maior](assets/grafico.svg)

## Como rodar

Requer Rust (cargo) — nenhuma crate é baixada.

```console
./bin/ara151 demo                        # treino demo (Dó maior, 90 BPM)
./bin/ara151 treino exemplo/pedido.json  # {tonica, modo, bpm} → treino
./bin/ara151 grafico assets/grafico.svg  # regenera o gráfico (determinístico)
./bin/ara151 serve                       # http://127.0.0.1:1510
make check                               # testes + gráfico byte a byte + demo + exemplo
```

## API local (127.0.0.1:1510)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara151","porta":1510}` |
| `GET /api/demo` | treino demo completo (escala, acorde, ritmo, ouvido) |
| `POST /api/treino` | `{tonica, modo, bpm}` → treino montado |

## Testes

```console
cargo test
```

8 testes de integração cobrindo frequências conhecidas, escalas/modos,
intervalos e acordes, ritmo, treino de ouvido determinístico,
demo/gráfico byte a byte e o servidor (health, página, demo e POST).

## Privacidade

Servidor só em `127.0.0.1:1510`, zero dependências, zero rede externa. O som
é sintetizado no seu navegador; nada é gravado nem enviado.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
