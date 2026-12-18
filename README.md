<p align="center">
  <img src="assets/logo/kubevigie.png" alt="Kube Vigie" width="160">
</p>

# Kube Vigie

A small Kubernetes watcher, written in Rust, that tells you **which container images running in your cluster have a newer version available**, and how big the jump is: `patch`, `minor` or `major`.

It exposes one Prometheus metric, so the answer lives in the tools you already use (Grafana, Alertmanager).

- **Light**: a single small binary, about 26 MiB of memory and ~1m CPU on a cluster of ~200 containers.
- **Complete**: checks containers and init containers of every pod, in every namespace.
- **Any registry** that speaks the Docker Registry v2 API (Docker Hub, GHCR, Quay, GitLab, Harbor, zot, ...), including private ones.
- **Read-only**: the only Kubernetes permission needed is `list` on `pods`.

## How it works

1. Every `CHECK_INTERVAL_SECONDS` (default 30 minutes) it lists the pods of the cluster.
2. For each image it asks the registry for the list of tags (once per repository, up to 10 repositories in parallel).
3. It looks for the newest tag that has **the same shape** as the running one (same `v` prefix, same suffix such as `-alpine`, same number of version parts), and compares the numbers.
4. It publishes the result as a metric.

Images whose tag is not a version (`latest`, a commit hash, ...) are skipped.

## Metric

```
kubevigie_is_latest_version{
  namespace, pod, container, container_type, image,
  current_version, latest_version, update_type
} 1
```

| Label | Meaning |
|---|---|
| `container_type` | `app` or `init` |
| `current_version` / `latest_version` | The running tag and the newest comparable tag |
| `update_type` | `none`, `patch`, `minor` or `major` |

The value is `1` when the image is up to date and `0` when a newer version exists.

Examples:

```promql
# Everything that is behind
kubevigie_is_latest_version == 0

# Only major updates, by namespace
count by (namespace) (kubevigie_is_latest_version{update_type="major"})
```

> The metric already carries the labels `namespace`, `pod` and `container` of the **checked** pod. Scrape it with `honorLabels: true` so Prometheus does not overwrite them with its own target labels (the Helm chart does this for you).

## Install

### With Helm

```sh
helm install kubevigie oci://ghcr.io/<owner>/charts/kubevigie \
  --namespace kubevigie --create-namespace
```

Main values:

| Value | Default | Description |
|---|---|---|
| `checkIntervalSeconds` | `1800` | Delay between two checks |
| `logLevel` | `info` | `RUST_LOG` filter |
| `registrySecrets` | `[]` | Names of `kubernetes.io/dockerconfigjson` secrets used for private registries |
| `serviceMonitor.enabled` | `false` | Create a Prometheus Operator `ServiceMonitor` (needs its CRDs) |
| `networkPolicy.enabled` | `false` | Only allow `networkPolicy.monitoringNamespace` to reach `/metrics` |

The image is published on Docker Hub as `<namespace>/kubevigie`, for `amd64` and `arm64`.

### From your machine

Kube Vigie uses your current kubeconfig context, so you can try it without installing anything in the cluster:

```sh
cargo run --release
```

Then open <http://localhost:8080/metrics>. The first check can take a minute or two on a large cluster.

## Configuration

All settings are environment variables.

| Variable | Default | Description |
|---|---|---|
| `CHECK_INTERVAL_SECONDS` | `1800` | Delay between two checks, must be greater than 0 |
| `LISTEN_ADDRESS` | `0.0.0.0:8080` | Address of the HTTP server (`/metrics`) |
| `RUST_LOG` | `info` | Log filter, for example `kubevigie=debug` |
| `REGISTRY_AUTH_FILES` | none | Comma separated paths of Docker `config.json` files |
| `REGISTRY_HOST`, `REGISTRY_USERNAME`, `REGISTRY_PASSWORD` | none | One registry, handy for local runs. Set all three or none |

### Private registries

Create a regular pull secret, mount its `.dockerconfigjson` as a file, and point `REGISTRY_AUTH_FILES` at it. With the Helm chart, list the secrets in `registrySecrets`: they are mounted and wired for you.

Basic authentication and the Bearer token flow (the `WWW-Authenticate` challenge used by Docker Hub, GHCR, Quay and most others) are supported.

## Grafana dashboard

`dashboards/kubevigie.json` is a tabbed dashboard (overview, major, minor, patch) with namespace and image filters. It uses Grafana's dashboard v2 schema (tested on Grafana 13.3): import it from **Dashboards > New > Import**.

## Build from source

```sh
cargo build --release
KUBECONFIG=~/.kube/config ./target/release/kubevigie
```

The checks run in CI:

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

## Limitations

- **Cloud registries with short-lived tokens** (Amazon ECR, Google Artifact Registry, Azure ACR) are not supported natively yet: tokens are not refreshed automatically.
- All namespaces and all images are checked. There is no include/exclude filter yet.
- A newer tag is **not** a statement about security: kubevigie does not scan images.
- Anonymous requests to Docker Hub are subject to its rate limits. Provide credentials if you hit them.

## Contributing

Issues and pull requests are welcome. Please run the three commands from "Build from source" before opening a pull request.

## License

Apache-2.0, see [LICENSE](LICENSE).
