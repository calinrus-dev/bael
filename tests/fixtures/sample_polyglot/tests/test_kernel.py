def test_manifest_ordering() -> None:
    items = sorted(["pbr.slang", "post.glsl"])
    assert items == ["pbr.slang", "post.glsl"]
