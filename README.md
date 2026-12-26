<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>Autobahn: Roadworks and Traffic in Germany</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The roadworks, closures, traffic warnings, charging
stations and lorry parks on the German motorways, from Die Autobahn GmbH des Bundes. [More](docs/autobahn.md).

```sql
SELECT * FROM autobahn_roadworks('A1') LIMIT 10
```

```sh
bazel build //:autobahn   # bazel-bin/autobahn.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
