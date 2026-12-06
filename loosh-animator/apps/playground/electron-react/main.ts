import {app,BrowserWindow} from 'electron';
import {fileURLToPath} from 'node:url';
const open=()=>{const w=new BrowserWindow({width:1100,height:760,title:'FLUSH Lab Electron',webPreferences:{contextIsolation:true,nodeIntegration:false,sandbox:true}});w.webContents.setWindowOpenHandler(()=>({action:'deny'}));w.webContents.on('will-navigate',e=>e.preventDefault());void w.loadFile(fileURLToPath(new URL('../dist/index.html',import.meta.url)));};
app.whenReady().then(()=>{open();app.on('activate',()=>{if(BrowserWindow.getAllWindows().length===0)open();});});app.on('window-all-closed',()=>{if(process.platform!=='darwin')app.quit();});
