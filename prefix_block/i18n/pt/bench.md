## Avaliação de desempenho

O ambiente de avaliação é o Apple M2 Max, com medições reais utilizando o perfil de configuração `bench` (otimização para links completos); todos os caminhos passaram na verificação determinística com fingerprints idênticos.

- Bytes da amostra original: 427563 B, bytes após codificação: 137305 B (taxa de compressão 3,11x)
- Tempo de construção do `build`: 33,29 ns/entry
- Tempo de consulta pontual do `get`: 556,38 ns/op
- Tempo de posicionamento do `seek`: 678,30 ns/op
- Tempo de percorrida sequencial do `iter`: 35,10 ns/entry
- `common_prefix_len` caminho vetorial: 21,62 ns/op
- `common_prefix_len` caminho escalar: 151,20 ns/op (aceleração 6,99x)
