from scripts.gen_assets import build_manifest


def test_manifest_ordering() -> None:
    manifest = build_manifest(["pbr.slang", "post.glsl"])
    assert list(manifest.keys()) == ["pbr.slang", "post.glsl"]
