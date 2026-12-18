# Kube Vigie

Tells which container images running in your cluster have a newer version available, and how big the jump is (`patch`, `minor` or `major`). It exposes the result as a Prometheus metric, `kubevigie_is_latest_version`.

It only needs read access to the pods of the cluster.

## Install

```sh
helm install kubevigie oci://ghcr.io/<owner>/charts/kubevigie \
  --namespace kubevigie --create-namespace
```

With the Prometheus Operator and a private registry:

```sh
helm install kubevigie oci://ghcr.io/<owner>/charts/kubevigie \
  --namespace kubevigie --create-namespace \
  --set serviceMonitor.enabled=true \
  --set 'registrySecrets={my-registry-secret}'
```

## Values

| Value | Default | Description |
|---|---|---|
| `image.repository` | `docker.io/<namespace>/kubevigie` | Image to run |
| `image.tag` | chart `appVersion` | Image tag |
| `image.pullPolicy` | `IfNotPresent` | Pull policy |
| `imagePullSecrets` | `[]` | Pull secrets for the kubevigie image itself |
| `checkIntervalSeconds` | `1800` | Delay between two checks, must be greater than 0 |
| `logLevel` | `info` | `RUST_LOG` filter |
| `registrySecrets` | `[]` | Names of `kubernetes.io/dockerconfigjson` secrets, in the release namespace, used to list the tags of private repositories |
| `podAnnotations` | `{}` | Extra pod annotations |
| `resources` | 10m / 64Mi, limit 192Mi | Container resources |
| `serviceMonitor.enabled` | `false` | Create a Prometheus Operator `ServiceMonitor` (needs its CRDs) |
| `serviceMonitor.interval` | `60s` | Scrape interval |
| `serviceMonitor.labels` | `{}` | Extra labels, for example the one your Prometheus selects on |
| `networkPolicy.enabled` | `false` | Only let `networkPolicy.monitoringNamespace` reach `/metrics` |
| `networkPolicy.monitoringNamespace` | `monitoring` | Namespace of your Prometheus |

The `ServiceMonitor` sets `honorLabels: true`: the metric carries the `namespace`, `pod` and `container` of the checked pod, and Prometheus must not overwrite them.

See the [project README](https://github.com/CHANGE_ME/kubevigie#readme) for the metric, the Grafana dashboard and the limitations.
