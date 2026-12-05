A cycle list and cycle assign now read every cycle event file in one batched tree walk instead of one git lookup per file, so they no longer slow down as the ledger grows.
