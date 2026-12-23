# Grid v1
Evenly partition each district along both axes. Round each offset down to a millimeter. Inset each block 6 m and make three columns of two lots facing south and north. Minimum lot size is 10 × 10 m. A BLAKE3 byte keyed by seed and home ID selects 1.50–4.05 m setbacks in 10 mm increments. Front doors face the horizontal frontage.

Authored lines reserve 5 m on either side using a conservative square buffer tested by separating axes. A lot touching that buffer or a plaza disk stays vacant with reserved_by identifying the first matching reservation. These are candidate grid lots, including land held for crossings. The engine cannot cut irregular cadastral parcels. Different districts cannot touch. Street geometry denotes centerlines, including at boundary endpoints.

Two further digest bytes vary the side yards and rear garden. Each side loses byte/1600 of remaining width. The rear loses byte/800 of remaining depth. The entrance stays centered on the frontage side. Even the smallest supported lot retains a positive footprint. Compile verifies containment independently after subdivision.
