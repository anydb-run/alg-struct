# vec_dist

Διαπλατφορμική βιβλιοθήκη διανυσματικών τελεστών για αναζήτηση διανυσμάτων και υπολογισμό αποστάσεων σε βάσεις δεδομένων, υλοποιημένη εξ ολοκλήρου σε ασφαές Rust με υποστήριξη `no_std`. Με το [fearless_simd](https://crates.io/crates/fearless_simd) επιταχύνει τους πυρήνες απόστασης αριθμών κινητής υποδιαστολής και zero-copy little-endian byte slice, ενώ παρέχει γρήγορο μετασχηματισμό Walsh-Hadamard χωρίς μήτρες και εκτιμητή δυαδικής κβαντισμού ενός bit.

## Χαρακτηριστικά

- Πυρήνες απόστασης: καλύπτουν την απόσταση Manhattan, την τετραγωνική απόσταση Ευκλείδους, την απόσταση Ευκλείδους, το εσωτερικό γινόμενο, την απόσταση συνήθων και τη νόρμα L2, καθώς και εκδόσεις zero-copy που διαβάζουν απευθείας little-endian byte slice
- Ορθογώνια περιστροφή χωρίς μήτρες: το `fwht_in_place` εκτελεί επιτόπου τον κανονικοποιημένο γρήγορο μετασχηματισμό Walsh-Hadamard με διανυσματικές πεταλούδες
- Δυαδικός κβαντισμός ενός bit: το `BinaryQuantizer` και το `BinaryCode` συνδυάζουν καθοριστική αναστροφή προσήμου με ορθογώνια περιστροφή για συμπίεση διανυσμάτων υψηλών διαστάσεων, παρέχοντας αμερόληπτες εκτιμήσεις του εσωτερικού γινομένου και της τετραγωνικής απόστασης Ευκλείδους
- Υλοποίηση χωρίς `unsafe`, υποστήριξη `no_std` και `alloc`

## Παράδειγμα χρήσης

```rust
use vec_dist::{BinaryQuantizer, cosine_f32, dot_f32, l2_sq_f32, l2_sq_f32_le};

fn main() {
  let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
  let b = [2.0f32, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 7.0];

  let l2_sq = l2_sq_f32(&a, &b).expect("l2_sq");
  let dot = dot_f32(&a, &b).expect("dot");
  let cos = cosine_f32(&a, &b).expect("cosine");

  let a_le: Vec<u8> = a.iter().flat_map(|v| v.to_le_bytes()).collect();
  let b_le: Vec<u8> = b.iter().flat_map(|v| v.to_le_bytes()).collect();
  let l2_sq_bytes = l2_sq_f32_le(&a_le, &b_le).expect("l2_sq_le");
  assert!((l2_sq - l2_sq_bytes).abs() < 1e-5);

  // Εκτίμηση δυαδικού κβαντισμού ενός bit με βάση ορθογώνια περιστροφή χωρίς μήτρες.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Περιγραφή διεπαφών

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: συναρτήσεις απόστασης διανυσμάτων σε slice
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: συναρτήσεις απόστασης zero-copy για little-endian byte slice
- `fwht_in_place`: επιτόπου κανονικοποιημένος γρήγορος μετασχηματισμός Walsh-Hadamard
- `BinaryQuantizer` και `BinaryCode`: διεπαφές κωδικοποίησης και εκτίμησης δυαδικού κβαντισμού ενός bit
- `Error`: αναρίθμηση σφαλμάτων για μη συμβατές διαστάσεις, μη έγκυρο μήκος byte και κενό διάνυσμα
