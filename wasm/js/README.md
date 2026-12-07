# @ricemath/dynamics

JavaScript wrapper of the ricemath-dynamics WebAssembly module (structural dynamics of
single- and multi-degree-of-freedom systems). The wrapper computes nothing: every result comes
from the WebAssembly module packaged with it.

## Install

```sh
npm install @ricemath/dynamics
```

Node 22 or later, or a browser with WebAssembly.

## Example (Node)

```js
import { load, DynamicsError } from '@ricemath/dynamics';

const m = await load(); // loads the packaged dynamics.wasm
console.log(m.version);
console.log(m.f64.freeResponse(20, 0.05, 0.01, 0, 0.1)); // { u, v, a }
try {
  m.f64.stepResponse(-1, 0.05, 1);
} catch (e) {
  if (e instanceof DynamicsError) console.log(e.code, e.input);
}
```

`load(bytes)` still accepts the module bytes or a compiled `WebAssembly.Module`.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-dynamics-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
