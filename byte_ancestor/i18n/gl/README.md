# `# Índice de prefixos de bytes`

`PrefixIndex` constrúe instantáneas inmutables para táboas de roteo e de subscrición con predominio de lectura sobre escritura. Coloca as ramas adxacentes en intervalos contiguos de nós e garda o camiño común só unha vez. A consulta segue un camiño para emparellar, sen asignar memoria nin depender da codificación de caracteres.

## `# Uso`

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` devolve, de máis curtos a máis longos, o número de bytes do prefixo e a referencia ao valor. O roteo descarta primeiro as entradas caducadas e despois toma o último elemento. A subscrición conserva todas as coincidencias. Un prefixo baleiro coincide con calquera chave; un prefixo repetido toma o último valor; varios suscritores co mesmo prefixo deben agruparse antes.

Na construción, ordéñase estabemente por bytes e despois agrúpase polo prefixo común. A consulta, ao atopar un nó con so unha rama ou que cubre todos os primeiros bytes, localízase directamente; nos demais emprégase busca binaria e compárase a etiqueta completa. O número de ramas está limitado polo conxunto de valores dun byte, e o tempo de execución crece de forma lineal coa lonxitude da chave de consulta. Actualizar require reconstruír a instantánea, e durante a transición deben reservarse memoria simultaneamente para o índice antigo, o novo e o búfer de construción.
