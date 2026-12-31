# anytag-core errors

`anytag_core::error::Error` groups failures by their cause. The associated
`*Kind` enums provide the specific case, and the `Result<T>` alias uses
`Error` as its error type.

| Error variant        | Meaning                                                            | Specific cases                                                                         |
| -------------------- | ------------------------------------------------------------------ | -------------------------------------------------------------------------------------- |
| `InvalidInput`       | Caller-provided input violates an API requirement.                 | Invalid coordinate range, incorrect byte length, malformed representation              |
| `InvalidKeyMaterial` | Cryptographic material does not meet the operation's requirements. | Invalid curve point, scalar out of range, invalid key representation                   |
| `CryptoOperation`    | A cryptographic operation cannot complete successfully.            | Authentication failure, backend operational failure                                    |
| `Encoding`           | Data cannot be represented in the requested format.                | Payload too large, field out of range, invalid field combination                       |
| `Unsupported`        | Requested functionality is unavailable.                            | Encoder not implemented, platform capability unavailable, protocol feature unavailable |

These public enums are non-exhaustive so additional error cases can be added
without requiring downstream users to account for every future variant.
`BackendFailure` is for operational failures reported by a cryptographic
backend. A catch-all `UnexpectedFailure` case was omitted because it did not
identify a cause or suggest a distinct recovery action.
