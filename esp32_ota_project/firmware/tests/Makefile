PY = py -3
.PHONY: test test-ceedling test-gcc test-python clean
all: test
test: test-ceedling test-gcc test-python
test-ceedling:
	cd ceedling && ceedling test:all
test-gcc:
	$(MAKE) -C gcc test
test-python:
	$(PY) -m pytest -q python
clean:
	$(MAKE) -C gcc clean
	cd ceedling && ceedling clean
	rm -rf python/__pycache__ python/.pytest_cache
