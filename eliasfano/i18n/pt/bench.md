## Avaliação de desempenho

O ambiente de avaliação é o Apple M2 Max, utilizando o perfil de configuração `bench` (com otimização para links completos) em testes reais; todos os caminhos foram verificados quanto à consistência de fingerprint por meio de resultados determinísticos.

- Ocupação de espaço: 6,48 bits/entrada (redução de aproximadamente 9,88 vezes em relação ao inteiro original de 64 bits)
- Codificação vetorial `from_sorted`: 2,41 ns/itens
- Codificação escalar `from_sorted`: 2,41 ns/itens
- Leitura aleatória de ponto único `get`: 17,73 ns/op
- Leitura em lote `get_batch`: 20,00 ns/op
- Busca pelo sucessor `next_geq`: 50,11 ns/op
- Iteração sequencial `iter`: 1,51 ns/itens
