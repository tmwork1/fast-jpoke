def test_import_native():
    import fast_jpoke

    assert fast_jpoke.__version__ == fast_jpoke.version()
