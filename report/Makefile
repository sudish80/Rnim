# Makefile for the rnim vs. Manim comparison report.
# Run from report/: make          # charts + PDF
#                 make pdf        # (re)compile the PDF
#                 make charts     # regenerate charts from CSV data
#                 make frames     # regenerate the 13 frame-pair figures
#                 make verify     # re-run the correctness harness
#                 make bench      # re-run the full benchmark suite (slow)
#                 make clean

PDFLATEX ?= pdflatex
PYTHON ?= python3

.PHONY: all pdf charts frames scenes verify bench clean

all: charts pdf

pdf:
	$(PDFLATEX) -interaction=nonstopmode main.tex
	$(PDFLATEX) -interaction=nonstopmode main.tex

charts:
	$(PYTHON) scripts/gen_charts.py

frames:
	$(PYTHON) scripts/gen_frames.py

scenes:
	@echo "render scenes: cd .. && manim render ...  /  cargo run --example report_scenes ..."; false

verify:
	$(PYTHON) scripts/verify.py

bench:
	$(PYTHON) scripts/bench.py

bench-scenes:
	$(PYTHON) scripts/bench_scenes.py

clean:
	rm -f *.aux *.log *.out *.toc *.lof *.lot main.pdf
	rm -f charts/*.tex
