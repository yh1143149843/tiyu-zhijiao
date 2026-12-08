"""Local adapter for the upstream PPT Master native exporter."""
import sys
from pathlib import Path

engine, source, destination = map(Path, sys.argv[1:4])
animated = sys.argv[4] == "1"
sys.path.insert(0, str(engine / "scripts"))

try:
    from pptx import Presentation  # Verify the required local runtime.
except ModuleNotFoundError:
    raise SystemExit("请先运行 install_ppt_master.ps1 安装课件导出依赖。")

from attribution_guard import require_skill_integrity
from svg_to_pptx import create_pptx_with_native_svg

require_skill_integrity()
ok = create_pptx_with_native_svg(
    sorted(source.glob("*.svg")),
    destination,
    resource_root=source,
    use_native_shapes=True,
    transition="fade" if animated else None,
    animation="fade" if animated else None,
    pptx_structure="flat",
    workers=1,
)
if not ok or not destination.is_file():
    raise SystemExit("PPT Master 没有生成文件。")
