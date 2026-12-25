# Test downloads and uploads

`expect download` waits until a file has arrived, then lets you look inside it.

<!-- run -->
```bt
# tests/report.bt
base http://localhost:8000

scenario "The report has every customer"
  goto /m1
  click --text Report
  expect download "report-*.csv"
  exec grep -c Ada ${download.path}
    expect stdout is 1
```

```console
$ bitti run tests/report.bt
PASS  tests/report.bt:3  The report has every customer  (130 ms)
1 passed, 0 failed in 382 ms
```

`*` in the name stands for any text. `${download.path}` is the file and `${download.name}` its name, for the steps that come after.

Each scenario has a download folder of its own, so a file from another test never counts. You find the files with the failure's screenshot, under `.bitti/runs/`.

A download gets 30 seconds. `--timeout-ms` on the line sets another limit.

## Compare a table

With [compara](https://github.com/andrey-usa/compara) installed, a download can be compared row by row with the file you expect:

```bt
  expect download "report-*.csv" compare expected.csv --key id
```

CSV, NDJSON and Parquet work, on either side. When something differs, the step fails with the counts, and a report of every changed row is kept beside the download. compara's own options go on the same line, such as `--tolerance 0.01` or `--trim`.

## Upload a file

```bt
# tests/support.bt
base http://localhost:3000

scenario "A request can have a file with it"
  goto /support
  select --label Category Orders
  fill --label Message "The lamp arrived broken."
  upload --label "Attachment (optional)" photo.txt
  click --text "Submit request"
  expect text "Thanks!"
  expect request POST */api/tickets json $.ticket.attachment is photo.txt
```

<!-- run: echo broken > tests/photo.txt -->
<!-- passes: bitti run tests/support.bt -->

The path starts from the test file, so keep the files you upload beside your tests. You can name more than one.
