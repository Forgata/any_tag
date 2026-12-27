# AnyTag

`anytag`: a tag-first SDK that turns any device into a rolling-key beacon that emits protocol-accurate frames where the hardware permits, and lets smart hosts self-report encrypted coordinates to a zero-knowledge relay without needing a crowd of `anytag` bystanders.

## 1. System Topology & Trust Boundaries

Three trust zones exist. No secret key ever crosses into the relay zone, and no plaintext coordinate ever leaves the tag or owner zone.

- **Tag Host (Untrusted at Rest for Master Secret):** Holds only the public anchor `P`, the chain seed `SK_0`, and the monotonic counter `i`. Even if someone dumps flash storage from a lost tag, they cannot derive the master private scalar `d` or decrypt historical locations reported under earlier `P_0 .. P_{i-1}` keys (once `SK_0` is ratcheted forward to `SK_i` and overwritten in flash).
- **Relay Server (Zero-Knowledge Store):** Sees only opaque 32-byte lookup keys (`lookup_id`), coarse timestamps, ephemeral public keys, and authenticated ciphertext. Holds zero identity metadata, zero user accounts, and zero decryption keys.
- **Owner Client (Root of Trust):** Holds `(d, P, SK_0)` inside platform-protected storage (Android Keystore / OS keyring / encrypted backup). It is the only component capable of reconstructing `d_j` for any epoch `j` and opening sealed location blobs.

```mermaid
flowchart TD
    subgraph Z1["Trust Zone 1: TAG HOST (Untrusted at Rest for Master Secret)<br/>Stock Android via Kotlin/UniFFI, or MCU / Rooted Linux<br/>Stores: (P, SK_i, i) — ratcheted in flash"]
        RTC["RTC / Alarm"] --> ENGINE["IdentityEngine: SK_i -> (u_i, v_i) -> P_i.x"]
        ENGINE --> BEACON["BeaconEncoder<br/>- apple_fm (MCU/root)<br/>- google_fmdn (0xFEAA)<br/>- local proximity frame"]
        ENGINE --> REPORTER["SelfReporter (smart hosts only)<br/>- reads OS GPS/network fix<br/>- seals 18B fix under P_i (ECIES)<br/>- POST /v1/reports (no auth ID)"]
    end

    SCAN["Local close-range scan<br/>(or Apple crowd if MCU/root)"]

    subgraph Z2["Trust Zone 2: RELAY SERVER (Zero-Knowledge Store)<br/>Sees only lookup_id, coarse timestamps, ephemeral pubkeys, ciphertext"]
        RELAY["ANYTAG RELAY (dumb KV / SQLite)<br/>index: (lookup_id, seen_at DESC)<br/>TTL: 7 days, fixed max size"]
    end

    subgraph Z3["Trust Zone 3: OWNER CLIENT (Root of Trust)<br/>Android Keystore / OS keyring / encrypted backup"]
        OWNER["OWNER CLIENT<br/>holds (d, P, SK_0)<br/>derives d_j, verifies GCM tag"]
    end

    BEACON -->|"BLE (2.4 GHz)"| SCAN
    REPORTER -.->|"HTTPS (JSON / binary) — ciphertext only"| RELAY
    OWNER -.->|"POST /v1/reports/query — lookup_id only"| RELAY
```

## 2. Workspace & Crate Boundaries

Split the repository so the core cryptography and wire framing stay `#![no_std]` (alloc-free where possible) and compile unchanged for Android (`.so` via `cargo-ndk` + `UniFFI`), desktop, and bare-metal targets later.

```text
anytag/
├── Cargo.toml                  # workspace root
├── crates/
│   ├── anytag-core/            # #![no_std]: P-224 affine ratchet, ECIES box, wire codecs
│   │   └── src/
│   │       ├── identity.rs     # IdentityState, forward ratchet, epoch math
│   │       ├── seal.rs         # ECIES (P-224 ECDH + KDF + AES-128-GCM) & 18B fix codec
│   │       ├── apple_fm.rs     # 6B AdvA + 22B AdvData + hint bit-packer/unpacker
│   │       ├── google_fmdn.rs  # 0xFEAA Service Data EID frame codec
│   │       └── traits.rs       # BeaconEncoder, ReportSink, Clock, Storage
│   ├── anytag-ffi/             # UniFFI wrapper exporting flat Kotlin types + errors
│   └── anytag-relay/           # minimal HTTP service (POST /v1/reports, /v1/reports/query)
└── android/
    └── anytag-android/         # Kotlin library + Foreground Service (built via Gradle CLI)
```

**Why `anytag-ffi` is separate from `anytag-core`:** UniFFI macros and `std::sync` locks stay isolated in `anytag-ffi`, keeping `anytag-core` clean for embedded targets and fast `cargo test` runs on your host machine.

## 3. Cryptographic State Machine & Forward Secrecy

Use NIST P-224 across the entire core so one curve serves both `apple_fm` wire compatibility and `SelfReporter` report sealing without maintaining two elliptic curve implementations.

### Provisioning (One-Time Setup)

1. Owner generates master scalar $d \in [1, n-1]$, public point $P = d \cdot G$, initial 32-byte chain seed $SK_0$, and `epoch_zero_unix: u64` (UTC seconds aligned to a rotation boundary).
2. Owner stores `(d, P, SK_0, epoch_zero_unix)` in its vault.
3. Owner transfers only `(P, SK_0, epoch_zero_unix, counter = 0)` to the Tag Host over local setup (QR code, BLE GATT, or USB serial). The master scalar `d` never touches the tag.

### Deterministic Epoch Derivation & Ratcheting

Define a fixed rotation period `EPOCH_SECS` (for example, `900` seconds = 15 minutes in active mode, or `86_400` seconds = 24 hours in low-power mode; encode the mode in a fixed schedule so the owner doesn't have to guess counter jumps):

$$SK_{i} = \mathrm{HKDF\text{-}SHA256}(\text{ikm} = SK_{i-1},\ \text{info} = \text{"anytag/sk/v1"})$$

$$(u_{i}, v_{i}) = \mathrm{HKDF\text{-}SHA256}(\text{ikm} = SK_{i},\ \text{info} = \text{"anytag/uv/v1"})$$

$$P_{i} = u_{i} \cdot P + v_{i} \cdot G, \qquad d_{i} = (u_{i} \cdot d + v_{i}) \bmod n$$

$$\text{lookup\_id}_{i} = \mathrm{SHA\text{-}256}(P_{i}.x)$$

- **Tag-side overwrite rule:** Every time the tag advances from `i - 1` to `i`, it atomically writes `(SK_i, i)` to persistent storage (SharedPreferences/encrypted file on Android, NVS/flash page on MCU) and drops `SK_{i-1}`. Someone who captures the tag at epoch `i` can compute future keys `>= i` until the owner revokes the tag, but cannot rewind to `0 .. i - 1`.
- **Owner-side recovery:** Because the owner retains `SK_0` (or periodic checkpoints `(SK_k, k)`), it can walk forward to any epoch `j` in microseconds and compute both `P_j` and `d_j`.

## 4. Wire Contracts & Binary Layouts

### A. Plaintext Fix Struct (18 Bytes, Big-Endian)

Fixed width eliminates parsing ambiguity and keeps ciphertext length constant across every report (preventing payload-size fingerprinting on the relay):

| Offset | Size  | Field         | Encoding                                                 |
| :----- | :---- | :------------ | :------------------------------------------------------- |
| `0`    | `4 B` | `lat_e7`      | `i32`, degrees $\times 10^7$ (~1.1 cm resolution)        |
| `4`    | `4 B` | `lon_e7`      | `i32`, degrees $\times 10^7$                             |
| `8`    | `2 B` | `accuracy_m`  | `u16`, horizontal radius in meters (`0xFFFF` if unknown) |
| `10`   | `8 B` | `captured_at` | `u64`, Unix timestamp in seconds                         |

### B. Sealed Envelope (`ReportEnvelope`, 108 Bytes Raw)

Identical whether produced by `SelfReporter` on an Android phone or by a future BLE bystander:

| Offset | Size   | Field           | Purpose                                                                                     |
| :----- | :----- | :-------------- | :------------------------------------------------------------------------------------------ |
| `0`    | `32 B` | `lookup_id`     | `SHA-256(P_i.x)` used as the relay index key                                                |
| `32`   | `8 B`  | `bucket_ts`     | `captured_at` rounded down to the nearest 15 minutes (reduces timing correlation)           |
| `40`   | `29 B` | `eph_pub`       | Compressed P-224 ephemeral point $R = r \cdot G$ (`0x02`/`0x03` prefix + 28B `R.x`)         |
| `69`   | `18 B` | `ciphertext`    | AES-128-GCM output over the 18B fix struct                                                  |
| `87`   | `16 B` | `gcm_tag`       | 128-bit GCM authentication tag (`AAD = lookup_id \|\| bucket_ts`)                           |
| `103`  | `1 B`  | `version_flags` | High nibble = version (`0x1`), low nibble = source (`0x1` = self-report, `0x2` = BLE relay) |
| `104`  | `4 B`  | `reserved`      | Zero-filled (`0x00000000`)                                                                  |

Binding `lookup_id || bucket_ts` into GCM Additional Authenticated Data (AAD) stops a hostile relay from copying a valid ciphertext under a different `lookup_id` or shifting its coarse bucket without breaking tag verification.

### C. `BeaconEncoder` Targets

Each target consumes `(P_i.x: [u8; 28], status: u8)` and returns a capability-checked frame:

- **`AppleFindMy` (`0x004C`, subtype `0x12`, length `0x19`):** Splits `P_i.x` across `adv_a[0..6]` (with top 2 bits forced to `0b11` for Random Static address compliance) and `mfg_payload[3..25]`, saving the overwritten 2 MSBs of `P_i.x[0]` in the top 2 bits of `hint`. Marks `requires_custom_adv_a = true` so callers know stock unrooted Android cannot emit a decryptable frame for Apple bystanders, while rooted Linux / HCI / ESP32 / nRF52 targets can.
- **`GoogleFmdn` (Service UUID `0xFEAA`, frame type `0x40`/`0x41`):** Packs the 20-byte truncated identifier into Service Data without touching `AdvA`. Emits cleanly from stock Android `BluetoothLeAdvertiser` for local/lab interoperability (remembering Google's cloud relay still ignores unprovisioned EIDs).
- **`AnytagProximity` (local close-range beacon):** Emits a compact Service Data frame carrying the truncated `lookup_id[0..16]` and status byte so when you walk within Bluetooth range of your own tagged phone/device, the owner app locks onto it directly offline without polling the relay.

## 5. Relay API Contract (Zero-Knowledge, Stateless)

Two endpoints, strict byte limits, zero user sessions:

1. **`POST /v1/reports`**
   - **Body:** JSON array (or raw concatenated 108-byte frames with `Content-Type: application/vnd.anytag.reports`) capped at 32 envelopes per call.
   - **Validation:** Reject anything where envelope length $\neq 108$, `version != 1`, or `bucket_ts` is more than $\pm 24\text{h}$ from server clock.
   - **Storage:** `INSERT INTO reports (lookup_id, bucket_ts, envelope, expires_at) VALUES (?, ?, ?, ?)` with index `(lookup_id, bucket_ts DESC)` and `expires_at = now + 7 days`.
   - **Privacy hygiene:** Reverse proxy strips `X-Forwarded-For` and request logs before forwarding to `anytag-relay`.
2. **`POST /v1/reports/query`**
   - **Body:** `{ "lookup_ids": ["<64-char hex>", ...] }`, capped at 128 IDs per request (roughly 32 hours of 15-minute epochs plus drift margin).
   - **Response:** `{ "envelopes": ["<base64 108B>", ...] }` ordered by `bucket_ts DESC`.
   - **Sweep job:** Hourly `DELETE FROM reports WHERE expires_at < unixepoch()`.

## 6. End-to-End Runtime Workflows

### Tag Host Loop (Android Foreground Service)

1. Service starts with `foregroundServiceType="location|connectedDevice"` and holds `BLUETOOTH_ADVERTISE` plus location permissions (with battery optimization exempted on aggressive OEM skins like Xiaomi HyperOS).
2. On wake (every rotation tick or movement trigger), Kotlin calls `engine.currentBeacon(nowUnix, target)` across UniFFI.
3. If `nowUnix` crossed an epoch boundary, Rust ratchets `SK_i`, persists `(SK_i, i)` via the Kotlin storage callback, updates `P_i`, and returns fresh advertisement bytes.
4. Kotlin swaps the active `AdvertisingSet` payload (`startAdvertisingSet` / `setAdvertisingData`).
5. On the self-report cadence (for example, every 15 minutes when moving, or once per hour when stationary to save battery), Kotlin requests a single fused location fix, passes `(lat, lon, accuracy_m, nowUnix)` to `engine.sealSelfReport(...)`, queues the 108-byte envelope in a small local ring buffer if offline, and flushes queued envelopes to `POST /v1/reports` whenever connectivity returns (with random `0..60s` jitter so network bursts don't leak exact wake schedules).

### Owner Resolution Loop

1. User opens the map for a lookback window `[t_start, t_end]`.
2. anytag-core computes all candidate indices `j` covering `[t_start - 2 epochs, t_end + 2 epochs]` (absorbing clock drift between tag and owner), maps each j` -> (lookup_id_j, d_j)` in memory, and sends the batch of `lookup_id_j` values to `POST /v1/reports/query`.
3. For every returned 108-byte envelope, the owner looks up `d_j` by `envelope.lookup_id`, computes $S = d_j \cdot R$, derives `(aes_key, iv)` via HKDF-SHA256, verifies the 16-byte GCM tag with `AAD = lookup_id || bucket_ts`, and silently discards any corrupt or spoofed blob.
4. Surviving 18-byte fixes sort by exact captured_at (from inside the ciphertext, never trusting the relay's bucket_ts) and render on the map.

## 7. Build Order & Verification Milestones

1. `anytag-core` pure unit tests (cargo test): Verify affine identity $d_i \cdot G == P_i$ across 1,000 ratchet steps, round-trip `apple_fm` 6+22+hint bit packing across random P_i.x values (including all 4 combinations of the top 2 bits of P_i.x[0]), and assert that flipping any bit in `lookup_id`, `bucket_ts`, `ciphertext`, or `gcm_tag` fails AEAD open.
2. In-memory end-to-end simulation: Wire `TagHost -> Vec<Envelope> -> OwnerClient` in one integration test covering offline buffering, out-of-order delivery, and $\pm 2$ epoch clock skew.
3. `anytag-relay` binary: Single-file SQLite store + two endpoints + size/batch caps tested via `curl`.
4. `anytag-ffi` + `anytag-android`: Generate Kotlin bindings with `UniFFI`, cross-compile `aarch64-linux-android` via `cargo-ndk` straight from VS Code, and run the Foreground Service on your phone against your local relay first.
