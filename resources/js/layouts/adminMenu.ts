export interface MenuItem {
    label: string;
    href: string;
    feature?: 'members';
}

export interface MenuGroup {
    label: string;
    items: MenuItem[];
}

export const dashboard: MenuItem = { label: 'Dashboard', href: '/admin' };

export const menuGroups: MenuGroup[] = [
    {
        label: 'Master',
        items: [
            { label: 'Outlet', href: '/admin/outlets' },
            { label: 'Gudang', href: '/admin/warehouses' },
            { label: 'Kategori', href: '/admin/categories' },
            { label: 'Satuan', href: '/admin/units' },
            { label: 'Produk', href: '/admin/products' },
            { label: 'Supplier', href: '/admin/suppliers' },
            { label: 'Member', href: '/admin/members', feature: 'members' },
        ],
    },
    {
        label: 'Transaksi',
        items: [
            { label: 'Kasir', href: '/kasir' },
            { label: 'Stok', href: '/admin/stocks' },
            { label: 'Penyesuaian stok', href: '/admin/stock-adjustments' },
            { label: 'Pembelian', href: '/admin/purchases' },
            { label: 'Pengeluaran', href: '/admin/expenses' },
            { label: 'Kategori pengeluaran', href: '/admin/expense-categories' },
        ],
    },
    {
        label: 'Sistem',
        items: [
            { label: 'Akun kasir', href: '/admin/cashiers' },
            { label: 'Tagihan', href: '/admin/billing' },
        ],
    },
];

export function isActive(url: string, item: MenuItem): boolean {
    return url === item.href || (item.href !== '/admin' && url.startsWith(item.href));
}
