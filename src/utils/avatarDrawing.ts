import castUrl from "../assets/avatar-cast.png";

export const avatarCharacters = [
  { value: "coach", label: "青年男教练", cell: 0, mouthX: 262, mouthY: 283, mouthWidth: 33 },
  { value: "captain", label: "青年女教练", cell: 1, mouthX: 258, mouthY: 312, mouthWidth: 24 },
  { value: "mentor", label: "银发男导师", cell: 2, mouthX: 270, mouthY: 286, mouthWidth: 36 },
  { value: "senior", label: "银发女导师", cell: 3, mouthX: 262, mouthY: 305, mouthWidth: 25 },
  { value: "mascot", label: "少年男队员", cell: 4, mouthX: 261, mouthY: 306, mouthWidth: 26 },
  { value: "junior", label: "少女队员", cell: 5, mouthX: 269, mouthY: 313, mouthWidth: 23 },
] as const;
export type AvatarCharacter = typeof avatarCharacters[number];

let loading: Promise<HTMLImageElement> | undefined;
export function loadAvatarArt() {
  return loading ??= new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error("无法加载动漫角色图片。"));
    image.src = castUrl;
  });
}

export function drawAvatar(
  canvas: HTMLCanvasElement, image: HTMLImageElement, energy: number, title: string, time: number,
  character: AvatarCharacter, viseme?: number, coach?: (ctx:CanvasRenderingContext2D)=>void,
) {
  const context = canvas.getContext("2d");
  if (!context) throw new Error("无法绘制数字人画面。");
  const gradient = context.createLinearGradient(0, 0, 960, 540);
  gradient.addColorStop(0, "#122923");
  gradient.addColorStop(1, "#1e4940");
  context.fillStyle = gradient;
  context.fillRect(0, 0, 960, 540);
  context.strokeStyle = "#638c7c";
  context.lineWidth = 2;
  context.strokeRect(28, 28, 904, 484);
  context.fillStyle = "#e0eee5";
  context.font = "700 40px Microsoft YaHei, sans-serif";
  context.fillText(title || "体育课堂", 64, 118, 385);
  context.fillStyle = "#8ec0ab";
  context.font = "22px Microsoft YaHei, sans-serif";
  context.fillText(coach?"3D 体育教师":character.label, 66, 168);

  if(coach) coach(context);
  else {
  const scale = 450 / 512;
  const x = 468;
  const y = 45;
  const size = Math.min(image.width / 3, image.height / 2);
  context.drawImage(image, character.cell % 3 * size, Math.floor(character.cell / 3) * size, size, size,
    x, y, 450, 450);

  const closed = viseme === 0 || viseme === 21;
  if (!closed && (energy > 0.07 || viseme !== undefined)) {
    const centerX = x + character.mouthX * scale;
    const centerY = y + character.mouthY * scale;
    const rounded = viseme !== undefined && viseme >= 7 && viseme <= 10;
    const height = (rounded ? 6 : 3.5) + energy * 9;
    const width = character.mouthWidth * scale * (rounded ? .62 : .86);
    context.fillStyle = "#633437";
    context.beginPath();
    context.ellipse(centerX, centerY + 1, width, height, 0, 0, 2 * Math.PI);
    context.fill();
    if (!rounded && height > 7) {
      context.fillStyle = "#f5dbca";
      context.beginPath();
      context.ellipse(centerX, centerY - height * .48, width * .73, height * .2, 0, 0, 2 * Math.PI);
      context.fill();
    }
  }

  }
  context.strokeStyle = "#eab55b";
  context.lineWidth = 3;
  context.beginPath();
  for (let position = 0; position <= 360; position += 5) {
    const waveY = 412 + Math.sin(position * .095 + time * 15) * Math.sin(position / 360 * Math.PI) * energy * 23;
    if (position === 0) context.moveTo(66, waveY);
    else context.lineTo(66 + position, waveY);
  }
  context.stroke();
}
