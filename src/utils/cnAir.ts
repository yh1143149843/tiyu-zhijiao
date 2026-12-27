// HJ 633—2026 表 3，实时报。Open-Meteo 原始浓度单位为 μg/m³。
const limits:Record<string,number[]>={
  pm2_5:[0,35,60,115,150,250,350,500],
  pm10:[0,50,120,250,350,420,500,600],
  sulphur_dioxide:[0,150,500,650,800],
  nitrogen_dioxide:[0,100,200,700,1200,2340,3090,3840],
  carbon_monoxide:[0,50,100,350,600,900,1200,1500], // 0.1 mg/m³
  ozone:[0,160,200,300,400,800,1000,1200]
};
export const pollutants=Object.keys(limits).join(",");
const index=[0,50,100,150,200,300,400,500];
function roundEven(x:number){
  const lower=Math.floor(x);
  return x-lower===.5?lower+lower%2:Math.round(x);
}
export function cnAir(data:Record<string,number>|undefined){
  let aqi=0,missing=false;
  for(const [name,points] of Object.entries(limits)){
    const value=data?.[name];
    if(typeof value!=="number" || !Number.isFinite(value) || value<0){missing=true;continue}
    const c=roundEven(name==="carbon_monoxide"?value/100:value);
    const i=points.findIndex((v,j)=>j>0 && c<=v);
    const score=i<0?index[points.length-1]:index[i-1]+Math.ceil((c-points[i-1])*(index[i]-index[i-1])/(points[i]-points[i-1]));
    aqi=Math.max(aqi,score);
  }
  return missing && aqi<=100?null:aqi;
}
