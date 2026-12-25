# Run in a container

The repository has a `Dockerfile` with bitti and a Chromium in it, for x86-64 and Arm. bitti is built together with navigera, so get both:

<!-- not run -->
```console
$ git clone https://github.com/andrey-usa/navigera
$ git clone https://github.com/andrey-usa/bitti
$ docker build -f bitti/Dockerfile -t bitti .
```

Then run your tests against an app on your computer:

<!-- not run -->
```console
$ docker run --rm --network host -v "$PWD/tests:/tests:ro" bitti run /tests --base-url http://localhost:3000
```

The program in the container runs as an ordinary user, not as root. Any user id works, also the random ones that OpenShift gives.

Chrome's own sandbox is off there, because most containers don't allow it. The container is what keeps the page in.

## Get the report out

bitti writes to `/work` in the container. Mount a folder there:

```sh
mkdir -p out && chmod 777 out
docker run --rm --network host -v "$PWD/tests:/tests:ro" -v "$PWD/out:/work" \
  bitti run /tests --base-url http://localhost:3000 --html report.html
```

## Kubernetes

[`examples/kubernetes/job.yaml`](https://github.com/andrey-usa/bitti/blob/next/examples/kubernetes/job.yaml) runs the tests as a Job. The tests come from a ConfigMap, and the root file system is read-only:

<!-- not run -->
```console
$ kubectl create configmap bt-tests --from-file=tests/
$ kubectl apply -f job.yaml
$ kubectl logs -f job/bitti
```

If you write a Job of your own, keep two things from it:

- Give `/dev/shm` a few hundred megabytes of memory. Chrome needs it, and the usual 64 MB is too little.
- With a read-only file system, set `HOME=/tmp` and mount something writable at `/tmp` and `/work`.
