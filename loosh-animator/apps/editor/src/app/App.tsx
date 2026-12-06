import React from 'react';
import {Workspace} from '../layout/Workspace.tsx';
import {EngineBridge,localReadTransport} from '../../../../packages/engine-bridge/src/index.ts';
export class App extends React.Component<{}, {engineStatus?:string}>{
 state:{engineStatus?:string}={};private alive=false;
 componentDidMount(){this.alive=true;if(new URLSearchParams(window.location.search).get('engine')!=='1')return;
  this.setState({engineStatus:'Rust · conectando'});const bridge=new EngineBridge(localReadTransport());
  void bridge.connect().then(()=>bridge.query({kind:'summary'})).then(p=>{if(this.alive)this.setState({engineStatus:`Rust fixture · rev ${p.revision} · lectura`});}).catch(()=>{if(this.alive)this.setState({engineStatus:'Rust fixture · sin conexión'});});
 }
 componentWillUnmount(){this.alive=false;}
 render(){return <Workspace engineStatus={this.state.engineStatus}/>;}
}
