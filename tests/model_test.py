import unittest
from concurrent.futures import ThreadPoolExecutor
from threading import Lock
CAP=2027
OPEN=1798779600
class Model:
 def __init__(self, wallets=()):
  self.wallets=set(wallets)
  self.lock=Lock()
 def claim(self, wallet, now):
  with self.lock:
   if now<OPEN or wallet in self.wallets or len(self.wallets)>=CAP: return False
   self.wallets.add(wallet)
   return True
class Tests(unittest.TestCase):
 def test_early(self):
  m=Model(); self.assertFalse(m.claim(1,OPEN-1)); self.assertEqual(len(m.wallets),0)
 def test_duplicate(self):
  m=Model(); self.assertTrue(m.claim(1,OPEN)); self.assertFalse(m.claim(1,OPEN))
 def test_final(self):
  m=Model(range(2026))
  with ThreadPoolExecutor(2) as e: results=list(e.map(lambda w:m.claim(w,OPEN),[3000,3001]))
  self.assertEqual(sum(results),1); self.assertEqual(len(m.wallets),CAP)
 def test_full(self):
  m=Model(range(CAP)); self.assertFalse(m.claim(3000,OPEN)); self.assertEqual(len(m.wallets),CAP)
if __name__=='__main__': unittest.main()
