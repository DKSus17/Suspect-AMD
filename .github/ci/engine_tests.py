"""Run every suite of the engine. One failed test fails the job."""
import sys
from workspace_tests import CARGO, run_tests


def main():
    # The loader changes crash-report state and GPU tests share one device,
    # submission queues and global settings. Other suites stay parallel.
    serial = ["suspect-loader", "suspect-gpu"]
    packages = [arg for name in serial for arg in ("-p", name)]
    exclusions = [arg for name in serial for arg in ("--exclude", name)]
    serial_code, _ = run_tests(CARGO + packages + ["--", "--test-threads=1"], "loader and GPU")
    code, _ = run_tests(CARGO + ["--workspace"] + exclusions, "remaining engine tests")
    return serial_code or code


if __name__ == "__main__":
    sys.exit(main())