# Transactions data parser

Consist library and CLI utilities for parse, convert
and compare some financial data.

## Supported transaction formats

- bin
- txt
- csv

## How to use CLI

Convert transaction from csv format to bin:

```bash
converter --input=file.csv --input-format=csv --output-format=bin
```

Compare two transaction files with different formats:

```bash
comparer --file1=file.bin --format1=bin --file2=file1.csv --format2=csv
```
