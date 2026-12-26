/-!
Outside the fragment on purpose: a product of two variables. The exporter must
refuse it and produce no JSON. See README.md.
-/

theorem product_le (a b : Int) : a * b ≤ a * b := Int.le_refl _
