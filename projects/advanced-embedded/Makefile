PY = py -3
.PHONY: test test-ceedling test-gcc test-python clean
all: test
test: test-ceedling test-gcc test-python
test-ceedling:
	cd tests/ceedling && ceedling test:all
test-gcc:
	$(MAKE) -C tests/gcc test
test-python:
	$(PY) -m pytest -q tests/python
clean:
	$(MAKE) -C tests/gcc clean
	cd tests/ceedling && ceedling clean
	rm -rf tests/python/__pycache__ tests/python/.pytest_cache
