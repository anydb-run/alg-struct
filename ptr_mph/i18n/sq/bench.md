## Vlerësimi i Performancës

Mjedisi i vlerësimit është Apple M2 Max, i matur në praktikë me skedarin e konfigurimit `bench` (me optimizim në kohën e lidhjes së plotë); kampioni prej dyqind mijë çelësash kaloi verifikimin e plotë të bijektivitetit dhe të konsistencës vektoriale/skalare.

- Shpenzimi i hapësirës: 2.662 bits/key
- Koha e ndërtimit: 15.79 ms
- Kërkimi në pikë i `index_hash`: 4.91 ns/op
- Kërkimi me pamje zero-kopjim i `PtrMphRef::index_hash`: 4.05 ns/op
- Kërkimi në grup me vektorë i `index_batch`: 3.68 ns/op
- Kërkimi në grup me skalarë i `index_batch`: 3.78 ns/op (përshpejtim 1.03 herë)
