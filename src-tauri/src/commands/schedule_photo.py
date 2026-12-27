"""Local timetable OCR. Return grid lines and words in one coordinate system."""
import json, sys
import cv2
import numpy as np
from rapidocr_onnxruntime import RapidOCR

image = cv2.imdecode(np.fromfile(sys.argv[1], dtype=np.uint8), cv2.IMREAD_COLOR)
h, w = image.shape[:2]
scale = min(2600 / max(h,w), max(1, 1350 / w))
image = cv2.resize(image, None, fx=scale, fy=scale, interpolation=cv2.INTER_CUBIC)
# Flatten the dominant paper grid before measuring rows.
def flatten(src):
    gray = cv2.cvtColor(src, cv2.COLOR_BGR2GRAY)
    mask = cv2.adaptiveThreshold(gray,255,cv2.ADAPTIVE_THRESH_MEAN_C,cv2.THRESH_BINARY_INV,31,12)
    contours,_ = cv2.findContours(mask,cv2.RETR_LIST,cv2.CHAIN_APPROX_SIMPLE)
    for c in sorted(contours,key=cv2.contourArea,reverse=True):
        if cv2.contourArea(c)<gray.size*.25: break
        q=cv2.approxPolyDP(c,.018*cv2.arcLength(c,True),True)
        if len(q)!=4 or not cv2.isContourConvex(q): continue
        pts=q.reshape(4,2).astype(np.float32)
        pts=pts[np.argsort(pts[:,1])]
        a,b=sorted(pts[:2],key=lambda p:p[0])
        d,c=sorted(pts[2:],key=lambda p:p[0])
        x=int(max(np.linalg.norm(a-b),np.linalg.norm(d-c)))
        y=int(max(np.linalg.norm(a-d),np.linalg.norm(b-c)))
        if min(x,y)<160: continue
        mat=cv2.getPerspectiveTransform(np.float32([a,b,c,d]),np.float32([[6,6],[x+6,6],[x+6,y+6],[6,y+6]]))
        return cv2.warpPerspective(src,mat,(x+12,y+12),borderValue=(255,255,255))
    return src

image = flatten(image)
gray = cv2.cvtColor(image, cv2.COLOR_BGR2GRAY)
ink = cv2.adaptiveThreshold(gray,255,cv2.ADAPTIVE_THRESH_MEAN_C,cv2.THRESH_BINARY_INV,21,6)

def lines(matrix):
    density = np.mean(matrix > 0, axis=0)
    hits = np.flatnonzero(density > .38)
    return [float(group.mean()) for group in np.split(hits, np.where(np.diff(hits)>4)[0]+1) if group.size]

engine = RapidOCR(intra_op_num_threads=4, inter_op_num_threads=1, max_side_len=2600)
result, _ = engine(image)
words = []
for box, text, score in result or []:
    points = np.array(box)
    x,y = points.mean(axis=0)
    words.append(dict(x=x,y=y,width=float(np.ptp(points[:,0])),height=float(np.ptp(points[:,1])),text=text.strip()))
import re
days = "一二三四五六日天"
heads = sorted((days.index(w["text"][-1]),w["x"],w["y"]) for w in words if re.fullmatch(r"(星期|周|礼拜)[一二三四五六日天]",w["text"]))
turn = 0
if len(heads)>=3:
    dx,dy=np.subtract(heads[-1][1:],heads[0][1:])
    turn=int(round(np.arctan2(dy,dx)/(np.pi/2)))%4
    for _ in range(turn):
        for w in words:
            w["width"],w["height"]=w["height"],w["width"]
            w["x"],w["y"]=w["y"],gray.shape[1]-1-w["x"]
        gray=np.rot90(gray)
        ink=np.rot90(ink)
import base64
preview = cv2.imencode(".jpg",np.rot90(image,turn),[cv2.IMWRITE_JPEG_QUALITY,88])[1]
print(json.dumps(dict(preview=base64.b64encode(preview).decode(),turn=turn,words=words,vertical=lines(ink),horizontal=lines(ink.T))))
