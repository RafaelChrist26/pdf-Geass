import React from 'react';
// Original 24x24 line icons, drawn for this project. Decorative: no text nodes, hidden from assistive tech.
const paths={
 open:'M3 7h6l2 2h10v10H3z',save:'M4 4h13l3 3v13H4z M8 4v5h8V4 M8 20v-6h8v6',
 undo:'M9 6l-5 5 5 5 M4 11h10a5 5 0 0 1 0 10h-4',redo:'M15 6l5 5-5 5 M20 11H10a5 5 0 0 0 0 10h4',
 zoomIn:'M10 4a6 6 0 1 0 0 12a6 6 0 1 0 0-12 M15 15l5 5 M10 7v6 M7 10h6',zoomOut:'M10 4a6 6 0 1 0 0 12a6 6 0 1 0 0-12 M15 15l5 5 M7 10h6',
 actual:'M4 5h16v14H4z M9 9l-2 2 2 2 M15 9l2 2-2 2',fitWidth:'M4 6v12 M20 6v12 M7 12h10 M7 12l3-3 M7 12l3 3 M17 12l-3-3 M17 12l-3 3',fitPage:'M7 3h10v18H7z M10 9h4 M10 13h4',
 first:'M6 5v14 M18 6l-8 6 8 6',prev:'M15 6l-6 6 6 6',next:'M9 6l6 6-6 6',last:'M18 5v14 M6 6l8 6-8 6',
 hand:'M8 13V6.5a1.5 1.5 0 0 1 3 0V11 M11 10V5a1.5 1.5 0 0 1 3 0v6 M14 11V7a1.5 1.5 0 0 1 3 0v8c0 4-2 6-6 6s-5-2-6-5l-1-3a1.5 1.5 0 0 1 3-1z',
 thumbs:'M4 4h7v7H4z M13 4h7v7h-7z M4 13h7v7H4z M13 13h7v7h-7z',panel:'M4 5h16v14H4z M15 5v14',comment:'M4 5h16v11H10l-4 4v-4H4z',
 shield:'M12 3l7 3v6c0 5-3 8-7 9-4-1-7-4-7-9V6z',form:'M5 4h14v16H5z M8 9h8 M8 13h8 M8 17h4',pages:'M8 3h10v14H8z M6 7v14h10',
 convert:'M5 8h12l-3-3 M19 16H7l3 3',gear:'M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6 M12 3v3 M12 18v3 M3 12h3 M18 12h3 M5.6 5.6l2.1 2.1 M16.3 16.3l2.1 2.1 M18.4 5.6l-2.1 2.1 M7.7 16.3l-2.1 2.1',
 info:'M12 4a8 8 0 1 0 0 16a8 8 0 1 0 0-16 M12 11v5 M12 8v.01',stack:'M4 8l8-4 8 4-8 4z M4 12l8 4 8-4 M4 16l8 4 8-4',
 print:'M7 8V4h10v4 M5 8h14v8H5z M7 14h10v6H7z',mail:'M4 6h16v12H4z M4 7l8 6 8-6',key:'M8 11a4 4 0 1 0 0-.01 M11 11h9 M17 11v3',
 edit:'M5 19l1-4 10-10 3 3-10 10z M14 7l3 3',check:'M5 12l4 4 10-10',bookmark:'M7 4h10v16l-5-4-5 4z',layers:'M4 9l8-4 8 4-8 4z M4 14l8 4 8-4',
 close:'M6 6l12 12 M18 6L6 18',highlight:'M4 17l9-9 4 4-9 9H4z M13 8l3-3 4 4-3 3',underline:'M7 4v7a5 5 0 0 0 10 0V4 M5 20h14',strike:'M5 12h14 M16 7c-1-2-3-3-5-3-3 0-5 2-5 4 0 4 10 2 10 6 0 2-2 4-5 4-3 0-5-1-6-3',note:'M5 4h14v12l-4 4H5z M15 20v-4h4',textbox:'M4 5h16v14H4z M8 9h8 M12 9v7',line:'M5 19L19 5',square:'M5 5h14v14H5z',circle:'M12 4a8 8 0 1 0 0 16 8 8 0 1 0 0-16',polygon:'M12 4l8 6-3 9H7l-3-9z',pencil:'M4 20l1-4 11-11 3 3-11 11z',search:'M10 4a6 6 0 1 0 0 12a6 6 0 1 0 0-12 M15 15l5 5',logo:'M5 19c0-8 5-13 14-14 0 9-5 14-14 14z M5 19l8-8'
};
export type IconName=keyof typeof paths;
export function Icon({n}:{n:IconName}){
 return <svg className="icon" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" focusable="false"><path d={paths[n]}/></svg>
}
