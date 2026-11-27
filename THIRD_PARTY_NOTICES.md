# Third-party notices

## Lucide icons

The user-interface icons of the desktop app (`Core/desktop-app/ui/icons.js`) and the browser extension
(`Extension/src/shared/icons.js`) are SVG data from [Lucide](https://lucide.dev), vendored (only the
icons in use, no runtime dependency).

```
ISC License

Copyright (c) for portions of Lucide are held by Cole Bemis 2013-2022 as part of Feather (MIT). All other copyright (c) for Lucide are held by Lucide Contributors 2022.

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

Portions derived from Feather (https://github.com/feathericons/feather):

```
The MIT License (MIT)

Copyright (c) 2013-2023 Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## ZXing

The Android app draws and decodes QR codes (camera scan, QR codes in an image) with
[ZXing](https://github.com/zxing/zxing) core (`com.google.zxing:core`), on the device.

```
Copyright (C) 2008 ZXing authors

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

## 2FA Directory

Password health's "Turn on two-factor sign-in" check uses an offline list of the sites that offer a
second step at sign-in, with links to how to turn it on (`Core/core/data/2fa-directory.tsv`). It is data
from the [2FA Directory](https://2fa.directory) ([2factorauth/twofactorauth](https://github.com/2factorauth/twofactorauth)),
reduced to each site's domain, methods and documentation link by `scripts/update-site-security.mjs`.

```
The MIT License (MIT)

Copyright © 2021 2factorauth (https://github.com/2factorauth) and Contributors.

Permission is hereby granted, free of charge, to any person
obtaining a copy of this software and associated documentation
files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.
```

```
The MIT License (MIT)

Copyright (c) 2014-2020 Josh Davis

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

## Passkeys Directory

Password health's "Add a passkey" suggestion uses an offline list of the sites that support
passkeys, with links to how to add one (`Core/core/data/passkeys-directory.tsv`). It is data from the
[Passkeys Directory](https://passkeys.2fa.directory) ([2factorauth/passkeys](https://github.com/2factorauth/passkeys))
by 2factorauth and contributors, licensed under the
[Creative Commons Attribution 4.0 International License](https://creativecommons.org/licenses/by/4.0/)
(CC BY 4.0). Changes: reduced to each site's domain, passkey modes and documentation link by
`scripts/update-site-security.mjs`. No icons from the directory are used.

## EFF large wordlist (passphrases)

Generated passphrases use real English words from the [EFF large wordlist](https://www.eff.org/dice)
(7,776 words, `Core/core/src/wordlist/eff_large.txt`, embedded in the core). The list is by the
Electronic Frontier Foundation, licensed under the
[Creative Commons Attribution 3.0 United States License](https://creativecommons.org/licenses/by/3.0/us/)
(CC BY 3.0 US). Changes: the dice numbers in front of each word were removed, leaving one word per line.

## Common passwords list (no third-party data)

The password checks of the save prompts and editors, and the strength estimate, look passwords up
in `Core/core/data/common-passwords.txt` (about 1,300 entries: number runs, keyboard rows, common
words, names, pets, teams and places, and words of love in the apps' languages). The list was
written for Passyble from general knowledge of what people pick; no third-party password list was
copied into it, so it is covered by the project's own licence. It is bundled into the core and
used on the device only. If a larger published list replaces it later (for example the MIT-licensed
SecLists `Passwords/Common-Credentials` lists), its source and licence go here.

## Rust crates for encrypted imports

The core (`Core/core/`, linked into the Windows app and the Android library) opens password-protected exports of other
apps with these crates from crates.io, pinned in `Core/core/Cargo.toml` and `Cargo.lock`. Each is used under the licence
named; their full texts ship with the crates' sources.

| crate | version | licence | used for |
|---|---|---|---|
| [keepass](https://github.com/sseemayer/keepass-rs) | 0.15.3 | MIT | KeePass `.kdbx` / `.kdb` databases (feature `import-kdbx`) |
| [pgp](https://github.com/rpgp/rpgp) (rPGP) | 0.21.0 | MIT OR Apache-2.0 | passphrase-encrypted OpenPGP messages, Proton Pass (feature `import-pgp`) |
| [aes](https://github.com/RustCrypto/block-ciphers) | 0.8.4 | MIT OR Apache-2.0 | Bitwarden AES-256-CBC |
| [cbc](https://github.com/RustCrypto/block-modes) | 0.1.2 | MIT OR Apache-2.0 | Bitwarden AES-256-CBC |
| [aes-gcm](https://github.com/RustCrypto/AEADs) | 0.10.3 | Apache-2.0 OR MIT | Aegis and 2FAS AES-256-GCM |
| [hkdf](https://github.com/RustCrypto/KDFs) | 0.12.4 | MIT OR Apache-2.0 | Bitwarden key stretching |
| [pbkdf2](https://github.com/RustCrypto/password-hashes) | 0.12.2 | MIT OR Apache-2.0 | Bitwarden and 2FAS key derivation |
| [scrypt](https://github.com/RustCrypto/password-hashes) | 0.11.0 | MIT OR Apache-2.0 | Aegis key derivation |
| [zip](https://github.com/zip-rs/zip2) feature `aes-crypto` | 8.x (already used) | MIT | AES-encrypted ZIP members |

Pulled in by `keepass` and `pgp` (all permissive): RustCrypto ciphers, hashes, curves and modes (MIT OR Apache-2.0:
`aes` 0.9, `cipher` 0.5, `cbc` 0.2, `block-modes`, `salsa20`, `chacha20` 0.10, `twofish`, `blowfish`, `cast5`, `des`,
`idea`, `camellia`, `cfb-mode`, `ctr`, `eax`, `ocb3`, `aes-kw`, `cmac`, `ghash`, `polyval`, `md-5`, `ripemd`, `sha3`,
`sha1-checked`, `rsa`, `dsa`, `k256`, `p384`, `p521`, `ed25519`, `pkcs1`), `rust-argon2` (MIT/Apache-2.0),
`secrecy`, `snafu`, `derive_builder`, `num-bigint-dig`, `buffer-redux`, `crc24`, `replace_with`, `hex-literal`
(MIT OR Apache-2.0), `bitfields`, `bitvec`, `funty`, `radium`, `tap`, `wyz`, `darling`, `spin`, `libm`,
`blake2b_simd`, `convert_case` (MIT), `curve25519-dalek`, `ed25519-dalek`, `x25519-dalek`, `cx448` (BSD-3-Clause),
`fiat-crypto` (MIT OR Apache-2.0 OR BSD-1-Clause) and `constant_time_eq` (CC0-1.0 OR MIT-0 OR Apache-2.0). Only
symmetric (password) decryption is used from `pgp`; its public-key code, including `rsa` (RUSTSEC-2023-0071, a timing
side channel in RSA decryption), is never called.

## Space Grotesk

The user-interface font of the desktop app (`Core/desktop-app/ui/fonts/`), the browser extension
(`Extension/src/ui/fonts/`) and the Android app (`Android/app/src/main/res/font/space_grotesk.ttf`)
is [Space Grotesk](https://github.com/floriankarsten/space-grotesk), bundled unmodified (the
woff2 subsets come from the Fontsource package). A copy of the license sits next to the web font files
as `OFL.txt`.

```
Copyright 2020 The Space Grotesk Project Authors (https://github.com/floriankarsten/space-grotesk)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```
